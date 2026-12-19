use http::{HeaderMap, HeaderName, HeaderValue};

pub const HLS_PLAYLIST_CONTENT_TYPE: &str = "application/vnd.apple.mpegurl";
pub const PREVIEW_CONTENT_SECURITY_POLICY: &str = "default-src 'none';base-uri 'none';form-action 'none';frame-ancestors 'self';sandbox;style-src 'unsafe-inline';img-src https: data:;font-src https:";

fn static_headers(operation_id: &str) -> &'static [(&'static str, &'static str)] {
    match operation_id {
        "resumeUpload" => &[("upload-complete", "?0")],
        "getMainPlaylist" | "getMediaPlaylist" => &[("cache-control", "no-cache")],
        "previewNotificationTemplateAdmin" => {
            &[("content-security-policy", PREVIEW_CONTENT_SECURITY_POLICY)]
        }
        _ => &[],
    }
}

pub fn apply(operation_id: &str, headers: &mut HeaderMap) {
    for (name, value) in static_headers(operation_id) {
        headers.insert(
            HeaderName::from_static(name),
            HeaderValue::from_static(value),
        );
    }
}
