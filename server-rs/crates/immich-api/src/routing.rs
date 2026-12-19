use std::sync::Arc;

use axum::extract::{Request, State};
use axum::middleware::Next;
use axum::response::Response;
use http::header::ALLOW;
use http::uri::PathAndQuery;
use http::{StatusCode, Uri};

use crate::express::OriginalUri;

#[derive(Debug, Clone, PartialEq, Eq)]
enum Segment {
    Literal(String),
    Param,
}

#[derive(Debug, Default)]
pub struct Canonicalizer {
    templates: Vec<Vec<Segment>>,
}

impl Canonicalizer {
    pub fn new<'a>(templates: impl IntoIterator<Item = &'a str>) -> Self {
        let templates = templates
            .into_iter()
            .map(|template| {
                template
                    .split('/')
                    .skip(1)
                    .map(|segment| {
                        if segment.starts_with('{') && segment.ends_with('}') {
                            Segment::Param
                        } else {
                            Segment::Literal(segment.to_owned())
                        }
                    })
                    .collect()
            })
            .collect();
        Self { templates }
    }

    pub fn canonical(&self, path: &str) -> Option<String> {
        let trimmed = match path.strip_suffix('/') {
            Some(rest) if !rest.is_empty() => rest,
            _ => path,
        };
        let segments: Vec<&str> = trimmed.split('/').skip(1).collect();
        let mut best: Option<(usize, &Vec<Segment>)> = None;
        for template in &self.templates {
            if template.len() != segments.len() {
                continue;
            }
            let mut literals = 0;
            let matched = template
                .iter()
                .zip(&segments)
                .all(|(expected, actual)| match expected {
                    Segment::Literal(literal) => {
                        literals += 1;
                        literal.eq_ignore_ascii_case(actual)
                    }
                    Segment::Param => !actual.is_empty(),
                });
            if matched && best.is_none_or(|(count, _)| literals > count) {
                best = Some((literals, template));
            }
        }
        let (_, template) = best?;
        let mut out = String::with_capacity(trimmed.len());
        for (expected, actual) in template.iter().zip(&segments) {
            out.push('/');
            match expected {
                Segment::Literal(literal) => out.push_str(literal),
                Segment::Param => out.push_str(actual),
            }
        }
        Some(out)
    }
}

fn rewrite(uri: &Uri, path: &str) -> Option<Uri> {
    let path_and_query = match uri.query() {
        Some(query) => format!("{path}?{query}"),
        None => path.to_owned(),
    };
    let mut parts = uri.clone().into_parts();
    parts.path_and_query = Some(PathAndQuery::try_from(path_and_query).ok()?);
    Uri::from_parts(parts).ok()
}

pub async fn layer(
    State(canonicalizer): State<Arc<Canonicalizer>>,
    mut request: Request,
    next: Next,
) -> Response {
    let original = request.uri().clone();
    request
        .extensions_mut()
        .insert(OriginalUri(original.clone()));
    if let Some(path) = canonicalizer.canonical(original.path())
        && path != original.path()
        && let Some(uri) = rewrite(&original, &path)
    {
        *request.uri_mut() = uri;
    }
    let mut response = next.run(request).await;
    if response.status() == StatusCode::NOT_FOUND {
        response.headers_mut().remove(ALLOW);
    }
    response
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canonicalizes_like_express() {
        let canonicalizer = Canonicalizer::new([
            "/api/server/ping",
            "/api/assets/{id}",
            "/api/assets/statistics",
            "/custom.css",
        ]);
        assert_eq!(
            canonicalizer.canonical("/api/SERVER/PING").as_deref(),
            Some("/api/server/ping")
        );
        assert_eq!(
            canonicalizer.canonical("/api/server/ping/").as_deref(),
            Some("/api/server/ping")
        );
        assert_eq!(
            canonicalizer.canonical("/API/Assets/AbC").as_deref(),
            Some("/api/assets/AbC")
        );
        assert_eq!(
            canonicalizer.canonical("/api/assets/STATISTICS").as_deref(),
            Some("/api/assets/statistics")
        );
        assert_eq!(canonicalizer.canonical("/api//server/ping"), None);
        assert_eq!(canonicalizer.canonical("/api/xyz"), None);
    }
}
