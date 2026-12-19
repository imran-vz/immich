use std::path::{Path, PathBuf};

use uuid::Uuid;

use crate::ctx::Ctx;

pub const FOLDER_PROFILE: &str = "profile";

const RAW: &[(&str, &str)] = &[
    (".3fr", "image/3fr"),
    (".ari", "image/ari"),
    (".arw", "image/arw"),
    (".cap", "image/cap"),
    (".cin", "image/cin"),
    (".cr2", "image/cr2"),
    (".cr3", "image/cr3"),
    (".crw", "image/crw"),
    (".dcr", "image/dcr"),
    (".dng", "image/dng"),
    (".erf", "image/erf"),
    (".fff", "image/fff"),
    (".iiq", "image/iiq"),
    (".k25", "image/k25"),
    (".kdc", "image/kdc"),
    (".mrw", "image/mrw"),
    (".nef", "image/nef"),
    (".nrw", "image/nrw"),
    (".orf", "image/orf"),
    (".ori", "image/ori"),
    (".pef", "image/pef"),
    (".psd", "image/psd"),
    (".raf", "image/raf"),
    (".raw", "image/raw"),
    (".rw2", "image/rw2"),
    (".rwl", "image/rwl"),
    (".sr2", "image/sr2"),
    (".srf", "image/srf"),
    (".srw", "image/srw"),
    (".x3f", "image/x3f"),
];

const IMAGE: &[(&str, &str)] = &[
    (".avif", "image/avif"),
    (".bmp", "image/bmp"),
    (".gif", "image/gif"),
    (".jfif", "image/jpeg"),
    (".jpeg", "image/jpeg"),
    (".jpg", "image/jpeg"),
    (".png", "image/png"),
    (".webp", "image/webp"),
    (".heic", "image/heic"),
    (".heif", "image/heif"),
    (".hif", "image/heif"),
    (".insp", "image/jpeg"),
    (".jp2", "image/jp2"),
    (".jpe", "image/jpeg"),
    (".jxl", "image/jxl"),
    (".mpo", "image/jpeg"),
    (".svg", "image/svg"),
    (".tif", "image/tiff"),
    (".tiff", "image/tiff"),
];

const VIDEO: &[(&str, &str)] = &[
    (".3gp", "video/3gpp"),
    (".3gpp", "video/3gpp"),
    (".avi", "video/avi"),
    (".flv", "video/x-flv"),
    (".insv", "video/mp4"),
    (".m2t", "video/mp2t"),
    (".m2ts", "video/mp2t"),
    (".m4v", "video/x-m4v"),
    (".mkv", "video/x-matroska"),
    (".mov", "video/quicktime"),
    (".mp4", "video/mp4"),
    (".mpe", "video/mpeg"),
    (".mpeg", "video/mpeg"),
    (".mpg", "video/mpeg"),
    (".mts", "video/mp2t"),
    (".mxf", "application/mxf"),
    (".ts", "video/mp2t"),
    (".vob", "video/mpeg"),
    (".webm", "video/webm"),
    (".wmv", "video/x-ms-wmv"),
];

const SIDECAR: &[(&str, &str)] = &[(".xmp", "application/xml")];

const PROFILE_EXTENSIONS: &[&str] = &[
    ".avif", ".dng", ".heic", ".heif", ".jfif", ".jpeg", ".jpg", ".png", ".webp", ".svg",
];

pub fn media_location(ctx: &Ctx) -> String {
    ctx.env.detect_media_location()
}

pub fn get_folder_location(ctx: &Ctx, folder: &str, user_id: Uuid) -> PathBuf {
    Path::new(&media_location(ctx))
        .join(folder)
        .join(user_id.to_string())
}

fn basename(path: &str) -> &str {
    let trimmed = path.trim_end_matches('/');
    match trimmed.rfind('/') {
        Some(index) => &trimmed[index + 1..],
        None => trimmed,
    }
}

fn extname(path: &str) -> &str {
    let base = basename(path);
    match base.rfind('.') {
        Some(0) | None => "",
        Some(index) => &base[index..],
    }
}

pub fn get_filename_extension(path: &str) -> &str {
    let extension = extname(path);
    if extension.is_empty() && path.starts_with('.') && !path[1..].contains('.') {
        return path;
    }
    extension
}

pub fn lookup(filename: &str) -> &'static str {
    let extension = get_filename_extension(filename).to_lowercase();
    IMAGE
        .iter()
        .chain(RAW)
        .chain(VIDEO)
        .chain(SIDECAR)
        .find(|(candidate, _)| *candidate == extension)
        .map(|(_, mime)| *mime)
        .unwrap_or("application/octet-stream")
}

pub fn is_profile(filename: &str) -> bool {
    let extension = get_filename_extension(filename).to_lowercase();
    PROFILE_EXTENSIONS.contains(&extension.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extensions() {
        assert_eq!(get_filename_extension("a/b/c.JPG"), ".JPG");
        assert_eq!(get_filename_extension("noext"), "");
        assert_eq!(get_filename_extension(".bashrc"), ".bashrc");
        assert_eq!(get_filename_extension("a.b.webp"), ".webp");
        assert_eq!(lookup("/data/profile/x/y.webp"), "image/webp");
        assert_eq!(lookup("/data/profile/x/y.JPEG"), "image/jpeg");
        assert_eq!(lookup("/data/profile/x/y"), "application/octet-stream");
        assert!(is_profile("a.PNG"));
        assert!(!is_profile("a.gif"));
        assert!(!is_profile("hosts"));
    }
}
