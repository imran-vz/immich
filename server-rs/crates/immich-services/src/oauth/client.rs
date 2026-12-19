use std::sync::OnceLock;
use std::time::Duration;

use base64::Engine;
use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};
use immich_openapi::{AdminConfigOAuthDto, OAuthTokenEndpointAuthMethod};
use serde_json::{Map, Value};
use url::Url;

use super::jwt::{self, AlgCheck};
use crate::passkey::signature::{Hash, digest};

const USER_AGENT: &str = "openid-client/v6.9.1";
const WELL_KNOWN: &str = ".well-known/openid-configuration";

pub fn http() -> &'static reqwest::Client {
    static CLIENT: OnceLock<reqwest::Client> = OnceLock::new();
    CLIENT.get_or_init(|| {
        reqwest::Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .user_agent(USER_AGENT)
            .build()
            .unwrap_or_default()
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ClientAuth {
    None,
    Post,
    Basic,
}

#[derive(Debug, Clone)]
pub struct OAuthClient {
    pub metadata: Map<String, Value>,
    pub issuer: String,
    pub client_id: String,
    pub client_secret: String,
    auth: ClientAuth,
    pub signing_alg: String,
    userinfo_alg: Option<String>,
    tls_only: bool,
    timeout: Option<Duration>,
}

#[derive(Debug, Clone)]
pub struct TokenResult {
    pub access_token: String,
    pub id_token: Option<String>,
    pub id_token_claims: Option<Map<String, Value>>,
}

fn timeout_of(config: &AdminConfigOAuthDto) -> Option<Duration> {
    u64::try_from(config.timeout)
        .ok()
        .filter(|timeout| *timeout > 0)
        .map(Duration::from_secs)
}

fn check_protocol(url: &Url, enforce_https: bool) -> Result<(), ProtocolError> {
    if enforce_https && url.scheme() != "https" {
        return Err(ProtocolError::HttpsRequired);
    }
    if url.scheme() != "https" && url.scheme() != "http" {
        return Err(ProtocolError::Unsupported);
    }
    Ok(())
}

enum ProtocolError {
    HttpsRequired,
    Unsupported,
}

fn map_fetch_error(error: &reqwest::Error) -> String {
    if error.is_timeout() {
        "ClientError: operation timed out".to_owned()
    } else {
        "TypeError: fetch failed".to_owned()
    }
}

fn content_type(response: &reqwest::Response) -> Option<String> {
    response
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .map(|value| {
            value
                .split(';')
                .next()
                .unwrap_or_default()
                .trim()
                .to_lowercase()
        })
}

async fn json_body(response: reqwest::Response) -> Result<Map<String, Value>, String> {
    let content_type = content_type(&response);
    let text = response.text().await.map_err(|error| error.to_string())?;
    match serde_json::from_str::<Value>(&text) {
        Ok(Value::Object(map)) => Ok(map),
        Ok(_) => Err("ClientError: invalid response encountered".to_owned()),
        Err(_) if content_type.as_deref() != Some("application/json") => {
            Err("ClientError: unexpected response content-type".to_owned())
        }
        Err(_) => Err("ClientError: parsing error occured".to_owned()),
    }
}

pub async fn discover(config: &AdminConfigOAuthDto) -> Result<OAuthClient, String> {
    let server = Url::parse(&config.issuer_url).map_err(|_| "TypeError: Invalid URL".to_owned())?;
    let enforce_https = !config.allow_insecure_requests;
    let timeout = timeout_of(config);
    let resolve = !server.as_str().contains("/.well-known/");
    let mut target = server.clone();
    if resolve {
        match check_protocol(&server, enforce_https) {
            Err(ProtocolError::HttpsRequired) => {
                return Err("ClientError: only requests to HTTPS are allowed".to_owned());
            }
            Err(ProtocolError::Unsupported) => {
                return Err("ClientError: only requests to HTTP or HTTPS are allowed".to_owned());
            }
            Ok(()) => {}
        }
        let path = format!("{}/{WELL_KNOWN}", server.path().trim_end_matches('/'));
        target.set_path(&path);
    } else {
        match check_protocol(&server, enforce_https) {
            Err(ProtocolError::HttpsRequired) => {
                return Err(
                    "OperationProcessingError: only requests to HTTPS are allowed".to_owned(),
                );
            }
            Err(ProtocolError::Unsupported) => {
                return Err(
                    "OperationProcessingError: only HTTP and HTTPS requests are allowed".to_owned(),
                );
            }
            Ok(()) => {}
        }
    }
    target.set_fragment(None);

    let mut request = http()
        .get(target.as_str())
        .header(reqwest::header::ACCEPT, "application/json");
    if let Some(timeout) = timeout {
        request = request.timeout(timeout);
    }
    let response = request
        .send()
        .await
        .map_err(|error| map_fetch_error(&error))?;
    if response.status().as_u16() != 200 {
        return Err("ClientError: unexpected HTTP response status code".to_owned());
    }
    let metadata = json_body(response).await?;
    let issuer = metadata
        .get("issuer")
        .and_then(Value::as_str)
        .filter(|issuer| !issuer.is_empty())
        .ok_or_else(|| "ClientError: invalid response encountered".to_owned())?
        .to_owned();
    if resolve {
        let discovered = Url::parse(&issuer).map_err(|_| "TypeError: Invalid URL".to_owned())?;
        if discovered.as_str() != server.as_str() {
            return Err(
                "ClientError: discovered metadata issuer does not match the expected issuer"
                    .to_owned(),
            );
        }
    }
    if config.client_id.is_empty() {
        return Err("TypeError: \"clientId\" must be a non-empty string".to_owned());
    }

    let auth = if config.client_secret.is_empty() {
        ClientAuth::None
    } else {
        match config.token_endpoint_auth_method {
            OAuthTokenEndpointAuthMethod::ClientSecretPost => ClientAuth::Post,
            OAuthTokenEndpointAuthMethod::ClientSecretBasic => ClientAuth::Basic,
        }
    };

    Ok(OAuthClient {
        metadata,
        issuer,
        client_id: config.client_id.clone(),
        client_secret: config.client_secret.clone(),
        auth,
        signing_alg: config.signing_algorithm.clone(),
        userinfo_alg: Some(config.profile_signing_algorithm.clone()).filter(|alg| alg != "none"),
        tls_only: enforce_https,
        timeout,
    })
}

pub fn random_token() -> String {
    URL_SAFE_NO_PAD.encode(rand::random::<[u8; 32]>())
}

pub fn pkce_challenge(verifier: &str) -> String {
    URL_SAFE_NO_PAD.encode(digest(Hash::Sha256, verifier.as_bytes()))
}

fn form_url_encode(value: &str) -> String {
    let mut out = String::new();
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' => out.push(char::from(byte)),
            b' ' => out.push('+'),
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

impl OAuthClient {
    pub fn supports_pkce(&self) -> bool {
        match self.metadata.get("code_challenge_methods_supported") {
            Some(Value::Array(methods)) => methods.iter().any(|method| method == "S256"),
            Some(Value::String(methods)) => methods.contains("S256"),
            _ => false,
        }
    }

    pub fn end_session_endpoint(&self) -> Option<String> {
        self.metadata
            .get("end_session_endpoint")
            .and_then(Value::as_str)
            .map(str::to_owned)
    }

    pub fn jwks_uri(&self) -> Option<String> {
        self.metadata
            .get("jwks_uri")
            .and_then(Value::as_str)
            .map(str::to_owned)
    }

    fn endpoint(&self, name: &str) -> Result<Url, String> {
        let url = self
            .metadata
            .get(name)
            .and_then(Value::as_str)
            .and_then(|value| Url::parse(value).ok())
            .ok_or_else(|| {
                format!("authorization server metadata does not contain a valid \"as.{name}\"")
            })?;
        match check_protocol(&url, self.tls_only) {
            Ok(()) => Ok(url),
            Err(ProtocolError::HttpsRequired) => {
                Err("only requests to HTTPS are allowed".to_owned())
            }
            Err(ProtocolError::Unsupported) => {
                Err("only requests to HTTP or HTTPS are allowed".to_owned())
            }
        }
    }

    pub fn authorization_url(&self, params: &[(&str, &str)]) -> Result<String, String> {
        let mut url = self.endpoint("authorization_endpoint")?;
        let mut pairs: Vec<(String, String)> = Vec::new();
        for (key, value) in params {
            match pairs.iter_mut().find(|(existing, _)| existing == key) {
                Some(entry) => entry.1 = (*value).to_owned(),
                None => pairs.push(((*key).to_owned(), (*value).to_owned())),
            }
        }
        if !pairs.iter().any(|(key, _)| key == "client_id") {
            pairs.push(("client_id".to_owned(), self.client_id.clone()));
        }
        if !pairs
            .iter()
            .any(|(key, _)| key == "request_uri" || key == "request")
            && !pairs.iter().any(|(key, _)| key == "response_type")
        {
            pairs.push(("response_type".to_owned(), "code".to_owned()));
        }
        {
            let mut query = url.query_pairs_mut();
            for (key, value) in &pairs {
                query.append_pair(key, value);
            }
        }
        Ok(url.to_string())
    }

    fn with_timeout(&self, request: reqwest::RequestBuilder) -> reqwest::RequestBuilder {
        match self.timeout {
            Some(timeout) => request.timeout(timeout),
            None => request,
        }
    }

    fn validate_callback(&self, current: &Url, expected_state: &str) -> Result<String, String> {
        let get = |name: &str| -> Result<Option<String>, String> {
            let values: Vec<String> = current
                .query_pairs()
                .filter(|(key, _)| key == name)
                .map(|(_, value)| value.into_owned())
                .collect();
            if values.len() > 1 {
                return Err(format!("\"{name}\" parameter must be provided only once"));
            }
            Ok(values.into_iter().next())
        };
        if get("response")?.is_some_and(|value| !value.is_empty()) {
            return Err("\"parameters\" contains a JARM response".to_owned());
        }
        let iss = get("iss")?.filter(|value| !value.is_empty());
        let state = get("state")?;
        let iss_required = self
            .metadata
            .get("authorization_response_iss_parameter_supported")
            .is_some_and(|value| crate::passkey::webauthn::is_truthy(Some(value)));
        if iss.is_none() && iss_required {
            return Err("response parameter \"iss\" (issuer) missing".to_owned());
        }
        if let Some(iss) = &iss
            && iss != &self.issuer
        {
            return Err("unexpected \"iss\" (issuer) response parameter value".to_owned());
        }
        if state.as_deref() != Some(expected_state) {
            return Err(if state.is_none() {
                "response parameter \"state\" missing".to_owned()
            } else {
                "unexpected \"state\" response parameter value".to_owned()
            });
        }
        if get("error")?.is_some_and(|value| !value.is_empty()) {
            return Err("authorization response from the server is an error".to_owned());
        }
        if get("id_token")?.is_some() || get("token")?.is_some() {
            return Err("implicit and hybrid flows are not supported".to_owned());
        }
        get("code")?
            .filter(|code| !code.is_empty())
            .ok_or_else(|| "no authorization code in \"callbackParameters\"".to_owned())
    }

    pub async fn authorization_code_grant(
        &self,
        current_url: &str,
        expected_state: &str,
        code_verifier: Option<&str>,
    ) -> Result<TokenResult, String> {
        let current = Url::parse(current_url).map_err(|_| "TypeError: Invalid URL".to_owned())?;
        let mut redirect_uri = current.clone();
        redirect_uri.set_query(None);
        redirect_uri.set_fragment(None);
        let code = self.validate_callback(&current, expected_state)?;

        let token_endpoint = self.endpoint("token_endpoint")?;
        let mut body: Vec<(String, String)> = vec![
            ("redirect_uri".to_owned(), redirect_uri.to_string()),
            ("code".to_owned(), code),
        ];
        if let Some(verifier) = code_verifier {
            body.push(("code_verifier".to_owned(), verifier.to_owned()));
        }
        body.push(("grant_type".to_owned(), "authorization_code".to_owned()));
        let mut request = http()
            .post(token_endpoint.as_str())
            .header(reqwest::header::ACCEPT, "application/json")
            .header(
                reqwest::header::CONTENT_TYPE,
                "application/x-www-form-urlencoded;charset=UTF-8",
            );
        match self.auth {
            ClientAuth::None => body.push(("client_id".to_owned(), self.client_id.clone())),
            ClientAuth::Post => {
                body.push(("client_id".to_owned(), self.client_id.clone()));
                body.push(("client_secret".to_owned(), self.client_secret.clone()));
            }
            ClientAuth::Basic => {
                let credentials = format!(
                    "{}:{}",
                    form_url_encode(&self.client_id),
                    form_url_encode(&self.client_secret)
                );
                request = request.header(
                    reqwest::header::AUTHORIZATION,
                    format!("Basic {}", STANDARD.encode(credentials)),
                );
            }
        }
        let encoded = url::form_urlencoded::Serializer::new(String::new())
            .extend_pairs(&body)
            .finish();
        let response = self
            .with_timeout(request.body(encoded))
            .send()
            .await
            .map_err(|error| map_fetch_error(&error))?;
        if response.status().as_u16() != 200 {
            return Err(format!(
                "token endpoint responded with status {}",
                response.status()
            ));
        }
        let json = json_body(response).await?;
        let access_token = json
            .get("access_token")
            .and_then(Value::as_str)
            .filter(|token| !token.is_empty())
            .ok_or("\"response\" body \"access_token\" property must be a string")?
            .to_owned();
        let token_type = json
            .get("token_type")
            .and_then(Value::as_str)
            .filter(|token| !token.is_empty())
            .ok_or("\"response\" body \"token_type\" property must be a string")?
            .to_lowercase();
        if let Some(expires_in) = json.get("expires_in") {
            let value = match expires_in {
                Value::Number(number) => number.as_f64(),
                Value::String(text) => text.trim().parse::<f64>().ok(),
                _ => None,
            };
            if !value.is_some_and(|value| value.is_finite() && value >= 0.0) {
                return Err("\"response\" body \"expires_in\" property must be a number".to_owned());
            }
        }
        if json
            .get("refresh_token")
            .is_some_and(|token| !token.as_str().is_some_and(|token| !token.is_empty()))
        {
            return Err("\"response\" body \"refresh_token\" property must be a string".to_owned());
        }
        if json.get("scope").is_some_and(|scope| !scope.is_string()) {
            return Err("\"response\" body \"scope\" property must be a string".to_owned());
        }
        let mut id_token = None;
        let mut id_token_claims = None;
        if let Some(value) = json.get("id_token") {
            let token = value
                .as_str()
                .filter(|token| !token.is_empty())
                .ok_or("\"response\" body \"id_token\" property must be a string")?;
            id_token_claims = Some(jwt::validate_id_token(
                token,
                &self.signing_alg,
                &self.issuer,
                &self.client_id,
            )?);
            id_token = Some(token.to_owned());
        }
        if token_type != "bearer" && token_type != "dpop" {
            return Err("unsupported `token_type` value".to_owned());
        }
        Ok(TokenResult {
            access_token,
            id_token,
            id_token_claims,
        })
    }

    pub async fn fetch_userinfo(&self, access_token: &str) -> Result<Map<String, Value>, String> {
        let endpoint = self.endpoint("userinfo_endpoint")?;
        let accept = if self.userinfo_alg.is_some() {
            "application/jwt"
        } else {
            "application/json, application/jwt"
        };
        let response = self
            .with_timeout(
                http()
                    .get(endpoint.as_str())
                    .header(reqwest::header::ACCEPT, accept)
                    .header(
                        reqwest::header::AUTHORIZATION,
                        format!("Bearer {access_token}"),
                    ),
            )
            .send()
            .await
            .map_err(|error| map_fetch_error(&error))?;
        if response
            .headers()
            .contains_key(reqwest::header::WWW_AUTHENTICATE)
        {
            return Err(
                "server responded with a challenge in the WWW-Authenticate HTTP Header".to_owned(),
            );
        }
        if response.status().as_u16() != 200 {
            return Err(
                "\"response\" is not a conform UserInfo Endpoint response (unexpected HTTP status code)"
                    .to_owned(),
            );
        }
        let claims = if content_type(&response).as_deref() == Some("application/jwt") {
            let text = response.text().await.map_err(|error| error.to_string())?;
            let issuer_algs = self
                .metadata
                .get("userinfo_signing_alg_values_supported")
                .and_then(Value::as_array);
            let check = match (&self.userinfo_alg, issuer_algs) {
                (Some(alg), _) => AlgCheck::Exact(alg),
                (None, Some(list)) => AlgCheck::OneOf(list),
                (None, None) => AlgCheck::Missing,
            };
            jwt::validate_userinfo_jwt(&text, check, &self.issuer, &self.client_id)?
        } else {
            if self.userinfo_alg.is_some() {
                return Err("JWT UserInfo Response expected".to_owned());
            }
            json_body(response).await?
        };
        if !claims
            .get("sub")
            .and_then(Value::as_str)
            .is_some_and(|sub| !sub.is_empty())
        {
            return Err("\"response\" body \"sub\" property must be a string".to_owned());
        }
        Ok(claims)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pkce_challenge_matches_rfc() {
        assert_eq!(
            pkce_challenge("dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk"),
            "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM"
        );
        assert_eq!(random_token().len(), 43);
    }

    #[test]
    fn basic_auth_encoding() {
        assert_eq!(
            form_url_encode("a b-c_d.e!~*'()"),
            "a+b%2Dc%5Fd%2Ee%21%7E%2A%27%28%29"
        );
    }

    fn client(metadata: Value) -> OAuthClient {
        OAuthClient {
            metadata: metadata.as_object().cloned().unwrap_or_default(),
            issuer: "http://issuer".to_owned(),
            client_id: "client".to_owned(),
            client_secret: String::new(),
            auth: ClientAuth::None,
            signing_alg: "RS256".to_owned(),
            userinfo_alg: None,
            tls_only: false,
            timeout: None,
        }
    }

    #[test]
    fn authorization_url_order() {
        let client = client(serde_json::json!({
            "authorization_endpoint": "http://issuer/auth",
            "code_challenge_methods_supported": ["S256"],
        }));
        assert!(client.supports_pkce());
        let url = client
            .authorization_url(&[
                ("redirect_uri", "http://app/cb"),
                ("scope", "openid email"),
                ("state", "s"),
            ])
            .expect("test fixture");
        assert_eq!(
            url,
            "http://issuer/auth?redirect_uri=http%3A%2F%2Fapp%2Fcb&scope=openid+email&state=s&client_id=client&response_type=code"
        );
    }

    #[test]
    fn callback_validation() {
        let client =
            client(serde_json::json!({ "authorization_response_iss_parameter_supported": true }));
        let url = Url::parse("http://app/cb?code=c&state=s&iss=http%3A%2F%2Fissuer")
            .expect("test fixture");
        assert_eq!(
            client.validate_callback(&url, "s").expect("test fixture"),
            "c"
        );
        assert!(client.validate_callback(&url, "x").is_err());
        let url = Url::parse("http://app/cb?code=c&state=s").expect("test fixture");
        assert!(client.validate_callback(&url, "s").is_err());
        let url = Url::parse("http://app/cb?code=c&state=s&state=s&iss=http%3A%2F%2Fissuer")
            .expect("test fixture");
        assert!(client.validate_callback(&url, "s").is_err());
        let url = Url::parse("http://app/cb?error=access_denied&state=s&iss=http%3A%2F%2Fissuer")
            .expect("test fixture");
        assert!(client.validate_callback(&url, "s").is_err());
    }
}
