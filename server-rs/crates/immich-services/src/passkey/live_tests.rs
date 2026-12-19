use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use serde_json::{Value, json};

use super::authenticator::{Attestation, SoftAuthenticator};

const ORIGIN: &str = "http://localhost:2283";
const RP_ID: &str = "localhost";
const AAGUID_APPLE: [u8; 16] = [
    0xfb, 0xfc, 0x30, 0x07, 0x15, 0x4e, 0x4e, 0xcc, 0x8c, 0x0b, 0x6e, 0x02, 0x05, 0x57, 0xd7, 0xbd,
];

struct Live {
    base: String,
    http: reqwest::Client,
    log: Vec<Value>,
}

impl Live {
    async fn call(
        &mut self,
        name: &str,
        method: reqwest::Method,
        path: &str,
        token: Option<&str>,
        origin: Option<&str>,
        body: Option<Value>,
    ) -> Value {
        let mut request = self
            .http
            .request(method, format!("{}/api{path}", self.base))
            .header("user-agent", "passkey-live-test");
        if let Some(token) = token {
            request = request.bearer_auth(token);
        }
        if let Some(origin) = origin {
            request = request.header("origin", origin);
        }
        if let Some(body) = body {
            request = request.json(&body);
        }
        let response = request.send().await.expect("test fixture");
        let status = response.status().as_u16();
        let cookies: Vec<String> = response
            .headers()
            .get_all("set-cookie")
            .iter()
            .filter_map(|value| value.to_str().ok())
            .map(|value| {
                value
                    .split(';')
                    .next()
                    .unwrap_or_default()
                    .split('=')
                    .next()
                    .unwrap_or_default()
                    .to_owned()
            })
            .collect();
        let text = response.text().await.expect("test fixture");
        let body: Value = serde_json::from_str(&text).unwrap_or(Value::String(text));
        self.log.push(
            json!({ "name": name, "status": status, "body": masked(&body), "cookies": cookies }),
        );
        body
    }
}

fn masked(body: &Value) -> Value {
    let mut body = body.clone();
    if let Some(challenge) = body.get_mut("challenge") {
        *challenge = Value::String(format!(
            "<challenge:{}>",
            challenge.as_str().map(str::len).unwrap_or_default()
        ));
    }
    if let Some(id) = body.pointer_mut("/user/id") {
        *id = Value::String("<user-id>".to_owned());
    }
    for key in [
        "accessToken",
        "userId",
        "id",
        "createdAt",
        "updatedAt",
        "usedAt",
    ] {
        if let Some(value) = body.get_mut(key)
            && !value.is_null()
        {
            *value = Value::String(format!("<{key}>"));
        }
    }
    if let Value::Array(items) = &mut body {
        for item in items {
            *item = masked(item);
        }
    }
    body
}

fn passkey_config(config: &Value, passkey: Value) -> Value {
    let mut config = config.clone();
    config["passkey"] = passkey;
    config
}

#[tokio::test]
#[ignore]
async fn live_passkey_ceremonies() {
    let base = std::env::var("PASSKEY_LIVE_BASE").expect("test fixture");
    let out = std::env::var("PASSKEY_LIVE_OUT").expect("test fixture");
    let mut live = Live {
        base,
        http: reqwest::Client::new(),
        log: Vec::new(),
    };
    let post = reqwest::Method::POST;
    let get = reqwest::Method::GET;

    let login = live
        .call(
            "login",
            post.clone(),
            "/auth/login",
            None,
            None,
            Some(json!({ "email": "admin@immich.cloud", "password": "admin" })),
        )
        .await;
    let token = login["accessToken"]
        .as_str()
        .expect("test fixture")
        .to_owned();
    let user_id = login["userId"].as_str().expect("test fixture").to_owned();
    let token = Some(token.as_str());
    let config = live
        .call("config", get.clone(), "/system-config", token, None, None)
        .await;
    let enabled = passkey_config(
        &config,
        json!({ "enabled": true, "domain": null, "additionalDomains": [] }),
    );
    let disabled = passkey_config(
        &config,
        json!({ "enabled": false, "domain": null, "additionalDomains": [] }),
    );

    live.call(
        "disable",
        reqwest::Method::PUT,
        "/system-config",
        token,
        None,
        Some(disabled.clone()),
    )
    .await;
    live.call(
        "start registration disabled",
        post.clone(),
        "/passkeys/registration/start",
        token,
        Some(ORIGIN),
        None,
    )
    .await;
    live.call(
        "start authentication disabled",
        post.clone(),
        "/passkeys/authentication/start",
        None,
        Some(ORIGIN),
        None,
    )
    .await;
    live.call(
        "enable",
        reqwest::Method::PUT,
        "/system-config",
        token,
        None,
        Some(enabled.clone()),
    )
    .await;

    live.call(
        "start registration no origin",
        post.clone(),
        "/passkeys/registration/start",
        token,
        None,
        None,
    )
    .await;
    live.call(
        "start registration bad origin",
        post.clone(),
        "/passkeys/registration/start",
        token,
        Some("not a url"),
        None,
    )
    .await;

    let none_key = SoftAuthenticator::new(11, AAGUID_APPLE);
    let options = live
        .call(
            "start registration",
            post.clone(),
            "/passkeys/registration/start",
            token,
            Some(ORIGIN),
            None,
        )
        .await;
    assert_eq!(
        options["user"]["id"].as_str().expect("test fixture"),
        URL_SAFE_NO_PAD.encode(user_id.as_bytes())
    );
    let challenge = options["challenge"]
        .as_str()
        .expect("test fixture")
        .to_owned();
    let registration = none_key.register(&challenge, ORIGIN, RP_ID, Attestation::None);
    live.call(
        "finish registration none",
        post.clone(),
        "/passkeys/registration/finish",
        token,
        Some(ORIGIN),
        Some(json!({ "response": registration })),
    )
    .await;
    live.call(
        "finish registration replay",
        post.clone(),
        "/passkeys/registration/finish",
        token,
        Some(ORIGIN),
        Some(json!({ "response": registration })),
    )
    .await;

    let options = live
        .call(
            "start registration 2",
            post.clone(),
            "/passkeys/registration/start",
            token,
            Some(ORIGIN),
            None,
        )
        .await;
    let challenge = options["challenge"]
        .as_str()
        .expect("test fixture")
        .to_owned();
    let duplicate = none_key.register(&challenge, ORIGIN, RP_ID, Attestation::None);
    live.call(
        "finish registration duplicate",
        post.clone(),
        "/passkeys/registration/finish",
        token,
        Some(ORIGIN),
        Some(json!({ "response": duplicate })),
    )
    .await;

    let mut packed_key = SoftAuthenticator::new(22, [0; 16]);
    let options = live
        .call(
            "start registration 3",
            post.clone(),
            "/passkeys/registration/start",
            token,
            Some(ORIGIN),
            None,
        )
        .await;
    let challenge = options["challenge"]
        .as_str()
        .expect("test fixture")
        .to_owned();
    let wrong_origin = packed_key.register(
        &challenge,
        "http://evil.example",
        RP_ID,
        Attestation::Packed,
    );
    live.call(
        "finish registration wrong origin",
        post.clone(),
        "/passkeys/registration/finish",
        token,
        Some(ORIGIN),
        Some(json!({ "response": wrong_origin })),
    )
    .await;
    let options = live
        .call(
            "start registration 4",
            post.clone(),
            "/passkeys/registration/start",
            token,
            Some(ORIGIN),
            None,
        )
        .await;
    let challenge = options["challenge"]
        .as_str()
        .expect("test fixture")
        .to_owned();
    let packed = packed_key.register(&challenge, ORIGIN, RP_ID, Attestation::Packed);
    live.call(
        "finish registration packed",
        post.clone(),
        "/passkeys/registration/finish",
        token,
        Some(ORIGIN),
        Some(json!({ "name": "My Key", "response": packed })),
    )
    .await;

    let mut unnamed = SoftAuthenticator::new(33, [0; 16]);
    unnamed.flags = 0x05;
    let options = live
        .call(
            "start registration 5",
            post.clone(),
            "/passkeys/registration/start",
            token,
            Some(ORIGIN),
            None,
        )
        .await;
    let challenge = options["challenge"]
        .as_str()
        .expect("test fixture")
        .to_owned();
    let response = unnamed.register(&challenge, ORIGIN, RP_ID, Attestation::Packed);
    live.call(
        "finish registration unnamed single device",
        post.clone(),
        "/passkeys/registration/finish",
        token,
        Some(ORIGIN),
        Some(json!({ "response": response })),
    )
    .await;

    let mut forged = SoftAuthenticator::new(44, [0; 16]);
    let options = live
        .call(
            "start registration 6",
            post.clone(),
            "/passkeys/registration/start",
            token,
            Some(ORIGIN),
            None,
        )
        .await;
    let challenge = options["challenge"]
        .as_str()
        .expect("test fixture")
        .to_owned();
    let mut response = forged.register(&challenge, ORIGIN, RP_ID, Attestation::Packed);
    let other = SoftAuthenticator::new(45, [0; 16]).register(
        &challenge,
        ORIGIN,
        RP_ID,
        Attestation::Packed,
    );
    response["response"]["attestationObject"] = other["response"]["attestationObject"].clone();
    live.call(
        "finish registration forged signature",
        post.clone(),
        "/passkeys/registration/finish",
        token,
        Some(ORIGIN),
        Some(json!({ "response": response })),
    )
    .await;
    forged.flags = 0x01;
    let options = live
        .call(
            "start registration 7",
            post.clone(),
            "/passkeys/registration/start",
            token,
            Some(ORIGIN),
            None,
        )
        .await;
    let challenge = options["challenge"]
        .as_str()
        .expect("test fixture")
        .to_owned();
    let response = forged.register(&challenge, ORIGIN, RP_ID, Attestation::None);
    live.call(
        "finish registration no uv",
        post.clone(),
        "/passkeys/registration/finish",
        token,
        Some(ORIGIN),
        Some(json!({ "response": response })),
    )
    .await;

    live.call(
        "start registration excludes",
        post.clone(),
        "/passkeys/registration/start",
        token,
        Some(ORIGIN),
        None,
    )
    .await;
    let list = live
        .call("search", get.clone(), "/passkeys", token, None, None)
        .await;
    let packed_id = list
        .as_array()
        .expect("test fixture")
        .iter()
        .find(|item| item["name"] == "My Key")
        .expect("test fixture")["id"]
        .as_str()
        .expect("test fixture")
        .to_owned();

    let options = live
        .call(
            "start authentication",
            post.clone(),
            "/passkeys/authentication/start",
            None,
            Some(ORIGIN),
            None,
        )
        .await;
    let challenge = options["challenge"]
        .as_str()
        .expect("test fixture")
        .to_owned();
    let assertion = packed_key.assert(&challenge, ORIGIN, RP_ID, Some(&user_id));
    live.call(
        "finish authentication",
        post.clone(),
        "/passkeys/authentication/finish",
        None,
        Some(ORIGIN),
        Some(json!({ "response": assertion })),
    )
    .await;
    live.call(
        "finish authentication replay",
        post.clone(),
        "/passkeys/authentication/finish",
        None,
        Some(ORIGIN),
        Some(json!({ "response": assertion })),
    )
    .await;

    let options = live
        .call(
            "start authentication 2",
            post.clone(),
            "/passkeys/authentication/start",
            None,
            Some(ORIGIN),
            None,
        )
        .await;
    let challenge = options["challenge"]
        .as_str()
        .expect("test fixture")
        .to_owned();
    packed_key.counter = 0;
    let replayed_counter = packed_key.assert(&challenge, ORIGIN, RP_ID, None);
    live.call(
        "finish authentication counter regression",
        post.clone(),
        "/passkeys/authentication/finish",
        None,
        Some(ORIGIN),
        Some(json!({ "response": replayed_counter })),
    )
    .await;
    let options = live
        .call(
            "start authentication 3",
            post.clone(),
            "/passkeys/authentication/start",
            None,
            Some(ORIGIN),
            None,
        )
        .await;
    let challenge = options["challenge"]
        .as_str()
        .expect("test fixture")
        .to_owned();
    packed_key.counter = 5;
    let mismatched_user = packed_key.assert(
        &challenge,
        ORIGIN,
        RP_ID,
        Some("00000000-0000-0000-0000-000000000000"),
    );
    live.call(
        "finish authentication user handle mismatch",
        post.clone(),
        "/passkeys/authentication/finish",
        None,
        Some(ORIGIN),
        Some(json!({ "response": mismatched_user })),
    )
    .await;
    let unknown = SoftAuthenticator::new(99, [0; 16]).assert(&challenge, ORIGIN, RP_ID, None);
    live.call(
        "finish authentication unknown credential",
        post.clone(),
        "/passkeys/authentication/finish",
        None,
        Some(ORIGIN),
        Some(json!({ "response": unknown })),
    )
    .await;
    let bad_origin = packed_key.assert(&challenge, "http://evil.example", RP_ID, None);
    live.call(
        "finish authentication bad origin",
        post.clone(),
        "/passkeys/authentication/finish",
        None,
        Some(ORIGIN),
        Some(json!({ "response": bad_origin })),
    )
    .await;
    let options = live
        .call(
            "start authentication 4",
            post.clone(),
            "/passkeys/authentication/start",
            None,
            Some(ORIGIN),
            None,
        )
        .await;
    let challenge = options["challenge"]
        .as_str()
        .expect("test fixture")
        .to_owned();
    let assertion = packed_key.assert(&challenge, ORIGIN, RP_ID, None);
    live.call(
        "finish authentication no handle",
        post.clone(),
        "/passkeys/authentication/finish",
        None,
        Some(ORIGIN),
        Some(json!({ "response": assertion })),
    )
    .await;

    live.call(
        "get",
        get.clone(),
        &format!("/passkeys/{packed_id}"),
        token,
        None,
        None,
    )
    .await;
    live.call(
        "search by id",
        get.clone(),
        &format!("/passkeys?id={packed_id}"),
        token,
        None,
        None,
    )
    .await;
    live.call(
        "update",
        reqwest::Method::PATCH,
        &format!("/passkeys/{packed_id}"),
        token,
        None,
        Some(json!({ "name": "Renamed" })),
    )
    .await;
    live.call(
        "update null",
        reqwest::Method::PATCH,
        &format!("/passkeys/{packed_id}"),
        token,
        None,
        Some(json!({ "name": null })),
    )
    .await;
    live.call(
        "get missing",
        get.clone(),
        "/passkeys/00000000-0000-4000-a000-000000000000",
        token,
        None,
        None,
    )
    .await;
    live.call(
        "delete",
        reqwest::Method::DELETE,
        &format!("/passkeys/{packed_id}"),
        token,
        None,
        None,
    )
    .await;
    live.call(
        "get deleted",
        get.clone(),
        &format!("/passkeys/{packed_id}"),
        token,
        None,
        None,
    )
    .await;
    live.call("search after", get.clone(), "/passkeys", token, None, None)
        .await;

    let domain = passkey_config(
        &config,
        json!({ "enabled": true, "domain": "https://photos.example.com", "additionalDomains": ["https://alt.example.com"] }),
    );
    live.call(
        "set domain",
        reqwest::Method::PUT,
        "/system-config",
        token,
        None,
        Some(domain),
    )
    .await;
    live.call(
        "start authentication untrusted",
        post.clone(),
        "/passkeys/authentication/start",
        None,
        Some(ORIGIN),
        None,
    )
    .await;
    live.call(
        "start authentication additional",
        post.clone(),
        "/passkeys/authentication/start",
        None,
        Some("https://alt.example.com"),
        None,
    )
    .await;
    live.call(
        "start authentication primary",
        post.clone(),
        "/passkeys/authentication/start",
        None,
        Some("https://photos.example.com"),
        None,
    )
    .await;
    let well_known = live
        .http
        .get(format!("{}/.well-known/webauthn", live.base))
        .send()
        .await
        .expect("test fixture");
    let status = well_known.status().as_u16();
    let body: Value = well_known.json().await.unwrap_or(Value::Null);
    live.log
        .push(json!({ "name": "well-known", "status": status, "body": body }));
    live.call(
        "restore",
        reqwest::Method::PUT,
        "/system-config",
        token,
        None,
        Some(passkey_config(
            &config,
            json!({ "enabled": false, "domain": null, "additionalDomains": [] }),
        )),
    )
    .await;
    tokio::time::sleep(std::time::Duration::from_millis(200)).await;
    let well_known = live
        .http
        .get(format!("{}/.well-known/webauthn", live.base))
        .send()
        .await
        .expect("test fixture");
    let status = well_known.status().as_u16();
    let body: Value = well_known.json().await.unwrap_or(Value::Null);
    live.log
        .push(json!({ "name": "well-known disabled", "status": status, "body": body }));

    std::fs::write(
        out,
        serde_json::to_string_pretty(&live.log).expect("test fixture"),
    )
    .expect("test fixture");
}
