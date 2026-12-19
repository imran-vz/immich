use immich_openapi::AssetTypeEnum;

pub type MimeEntry = (&'static str, &'static [&'static str]);

pub const RAW: &[MimeEntry] = &[
    (".3fr", &["image/3fr", "image/x-hasselblad-3fr"]),
    (".ari", &["image/ari", "image/x-arriflex-ari"]),
    (".arw", &["image/arw", "image/x-sony-arw"]),
    (".cap", &["image/cap", "image/x-phaseone-cap"]),
    (".cin", &["image/cin", "image/x-phantom-cin"]),
    (".cr2", &["image/cr2", "image/x-canon-cr2"]),
    (".cr3", &["image/cr3", "image/x-canon-cr3"]),
    (".crw", &["image/crw", "image/x-canon-crw"]),
    (".dcr", &["image/dcr", "image/x-kodak-dcr"]),
    (".dng", &["image/dng", "image/x-adobe-dng"]),
    (".erf", &["image/erf", "image/x-epson-erf"]),
    (".fff", &["image/fff", "image/x-hasselblad-fff"]),
    (".iiq", &["image/iiq", "image/x-phaseone-iiq"]),
    (".k25", &["image/k25", "image/x-kodak-k25"]),
    (".kdc", &["image/kdc", "image/x-kodak-kdc"]),
    (".mrw", &["image/mrw", "image/x-minolta-mrw"]),
    (".nef", &["image/nef", "image/x-nikon-nef"]),
    (".nrw", &["image/nrw", "image/x-nikon-nrw"]),
    (".orf", &["image/orf", "image/x-olympus-orf"]),
    (".ori", &["image/ori", "image/x-olympus-ori"]),
    (".pef", &["image/pef", "image/x-pentax-pef"]),
    (".psd", &["image/psd", "image/vnd.adobe.photoshop"]),
    (".raf", &["image/raf", "image/x-fuji-raf"]),
    (".raw", &["image/raw", "image/x-panasonic-raw"]),
    (".rw2", &["image/rw2", "image/x-panasonic-rw2"]),
    (".rwl", &["image/rwl", "image/x-leica-rwl"]),
    (".sr2", &["image/sr2", "image/x-sony-sr2"]),
    (".srf", &["image/srf", "image/x-sony-srf"]),
    (".srw", &["image/srw", "image/x-samsung-srw"]),
    (".x3f", &["image/x3f", "image/x-sigma-x3f"]),
];

pub const WEB_SUPPORTED_IMAGE: &[MimeEntry] = &[
    (".avif", &["image/avif"]),
    (".bmp", &["image/bmp"]),
    (".gif", &["image/gif"]),
    (".jfif", &["image/jpeg"]),
    (".jpeg", &["image/jpeg"]),
    (".jpg", &["image/jpeg"]),
    (".png", &["image/png", "image/apng"]),
    (".webp", &["image/webp"]),
];

const WEB_UNSUPPORTED_EXTRA: &[MimeEntry] = &[
    (".heic", &["image/heic"]),
    (".heif", &["image/heif"]),
    (".hif", &["image/heif"]),
    (".insp", &["image/jpeg"]),
    (".jp2", &["image/jp2"]),
    (".jpe", &["image/jpeg"]),
    (".jxl", &["image/jxl"]),
    (".mpo", &["image/jpeg"]),
    (".svg", &["image/svg"]),
    (".tif", &["image/tiff"]),
    (".tiff", &["image/tiff"]),
];

pub const VIDEO: &[MimeEntry] = &[
    (".3gp", &["video/3gpp"]),
    (".3gpp", &["video/3gpp"]),
    (
        ".avi",
        &[
            "video/avi",
            "video/msvideo",
            "video/vnd.avi",
            "video/x-msvideo",
        ],
    ),
    (".flv", &["video/x-flv"]),
    (".insv", &["video/mp4"]),
    (".m2t", &["video/mp2t"]),
    (".m2ts", &["video/mp2t"]),
    (".m4v", &["video/x-m4v"]),
    (".mkv", &["video/x-matroska"]),
    (".mov", &["video/quicktime"]),
    (".mp4", &["video/mp4"]),
    (".mpe", &["video/mpeg"]),
    (".mpeg", &["video/mpeg"]),
    (".mpg", &["video/mpeg"]),
    (".mts", &["video/mp2t"]),
    (".mxf", &["application/mxf"]),
    (".ts", &["video/mp2t"]),
    (".vob", &["video/mpeg"]),
    (".webm", &["video/webm"]),
    (".wmv", &["video/x-ms-wmv"]),
];

pub const SIDECAR: &[MimeEntry] = &[(".xmp", &["application/xml", "text/xml"])];

const POSSIBLY_ANIMATED_IMAGE_EXTENSIONS: &[&str] =
    &[".avif", ".gif", ".heic", ".heif", ".jxl", ".png", ".webp"];

const HEIF_IMAGE_EXTENSIONS: &[&str] = &[".avif", ".heic", ".heif", ".hif"];

const PROFILE_EXTENSIONS: &[&str] = &[
    ".avif", ".dng", ".heic", ".heif", ".jfif", ".jpeg", ".jpg", ".png", ".webp", ".svg",
];

const EXTENSION_OVERRIDES: &[(&str, &str)] = &[("image/jpeg", ".jpg")];

pub const OCTET_STREAM: &str = "application/octet-stream";

pub fn web_unsupported_image() -> impl Iterator<Item = &'static MimeEntry> {
    RAW.iter().chain(WEB_UNSUPPORTED_EXTRA)
}

pub fn image() -> impl Iterator<Item = &'static MimeEntry> {
    WEB_SUPPORTED_IMAGE.iter().chain(web_unsupported_image())
}

fn filtered(extensions: &'static [&'static str]) -> impl Iterator<Item = &'static MimeEntry> {
    image().filter(move |(extension, _)| extensions.contains(extension))
}

pub fn profile() -> impl Iterator<Item = &'static MimeEntry> {
    filtered(PROFILE_EXTENSIONS)
}

pub fn possibly_animated_image() -> impl Iterator<Item = &'static MimeEntry> {
    filtered(POSSIBLY_ANIMATED_IMAGE_EXTENSIONS)
}

pub fn heif_image() -> impl Iterator<Item = &'static MimeEntry> {
    filtered(HEIF_IMAGE_EXTENSIONS)
}

pub fn types() -> impl Iterator<Item = &'static MimeEntry> {
    image().chain(VIDEO).chain(SIDECAR)
}

pub fn keys<'a>(entries: impl Iterator<Item = &'a MimeEntry>) -> Vec<String> {
    entries
        .map(|(extension, _)| (*extension).to_owned())
        .collect()
}

pub fn get_filename_extension(path: &str) -> &str {
    let trimmed = path.trim_end_matches('/');
    let base = trimmed.rsplit('/').next().unwrap_or(trimmed);
    let extension = match base.rfind('.') {
        Some(index) if base[..index].chars().any(|c| c != '.') => &base[index..],
        _ => "",
    };
    if extension.is_empty() && path.starts_with('.') && !path[1..].contains('.') {
        return path;
    }
    extension
}

fn find<'a>(
    mut entries: impl Iterator<Item = &'a MimeEntry>,
    filename: &str,
) -> Option<&'a MimeEntry> {
    let extension = get_filename_extension(filename).to_lowercase();
    entries.find(|(key, _)| *key == extension)
}

fn is_type<'a>(filename: &str, entries: impl Iterator<Item = &'a MimeEntry>) -> bool {
    find(entries, filename).is_some()
}

pub fn is_asset(filename: &str) -> bool {
    is_image(filename) || is_video(filename)
}

pub fn is_image(filename: &str) -> bool {
    is_type(filename, image())
}

pub fn is_web_supported_image(filename: &str) -> bool {
    is_type(filename, WEB_SUPPORTED_IMAGE.iter())
}

pub fn is_heif_image(filename: &str) -> bool {
    is_type(filename, heif_image())
}

pub fn is_possibly_animated_image(filename: &str) -> bool {
    is_type(filename, possibly_animated_image())
}

pub fn is_profile(filename: &str) -> bool {
    is_type(filename, profile())
}

pub fn is_sidecar(filename: &str) -> bool {
    is_type(filename, SIDECAR.iter())
}

pub fn is_video(filename: &str) -> bool {
    is_type(filename, VIDEO.iter())
}

pub fn is_raw(filename: &str) -> bool {
    is_type(filename, RAW.iter())
}

pub fn lookup(filename: &str) -> &'static str {
    find(types(), filename)
        .and_then(|(_, mime_types)| mime_types.first().copied())
        .unwrap_or(OCTET_STREAM)
}

pub fn to_extension(mime_type: &str) -> Option<&'static str> {
    if let Some((_, extension)) = EXTENSION_OVERRIDES
        .iter()
        .find(|(candidate, _)| *candidate == mime_type)
    {
        return Some(extension);
    }
    types()
        .find(|(_, mime_types)| mime_types.contains(&mime_type))
        .map(|(extension, _)| *extension)
}

pub fn asset_type(filename: &str) -> AssetTypeEnum {
    let content_type = lookup(filename);
    if content_type.starts_with("image/") {
        return AssetTypeEnum::Image;
    }
    if content_type == "application/mxf" || content_type.starts_with("video/") {
        return AssetTypeEnum::Video;
    }
    AssetTypeEnum::Other
}

pub fn get_supported_file_extensions() -> Vec<String> {
    keys(image().chain(VIDEO))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extensions() {
        assert_eq!(get_filename_extension("a/b/IMG_1.JPG"), ".JPG");
        assert_eq!(get_filename_extension(".jpg"), ".jpg");
        assert_eq!(get_filename_extension(".hidden.png"), ".png");
        assert_eq!(get_filename_extension("noext"), "");
        assert_eq!(get_filename_extension("dir.d/file"), "");
    }

    #[test]
    fn lookups() {
        assert_eq!(lookup("photo.JPG"), "image/jpeg");
        assert_eq!(lookup("movie.avi"), "video/avi");
        assert_eq!(lookup("file.xyz"), OCTET_STREAM);
        assert_eq!(to_extension("image/jpeg"), Some(".jpg"));
        assert_eq!(to_extension("image/x-sony-arw"), Some(".arw"));
        assert_eq!(to_extension("video/x-msvideo"), Some(".avi"));
        assert_eq!(to_extension("nope/nope"), None);
    }

    #[test]
    fn classification() {
        assert!(is_raw("a.CR2"));
        assert!(is_image("a.cr2"));
        assert!(!is_web_supported_image("a.heic"));
        assert!(is_heif_image("a.avif"));
        assert!(is_possibly_animated_image("a.gif"));
        assert!(is_profile("a.svg"));
        assert!(!is_profile("a.gif"));
        assert!(is_sidecar("a.XMP"));
        assert!(is_asset("a.mxf"));
        assert_eq!(asset_type("a.mxf"), AssetTypeEnum::Video);
        assert_eq!(asset_type("a.heic"), AssetTypeEnum::Image);
        assert_eq!(asset_type("a.xmp"), AssetTypeEnum::Other);
    }

    #[test]
    fn ordering_matches_node() {
        let image = keys(image());
        assert_eq!(image.len(), 8 + 30 + 11);
        assert_eq!(image.first().map(String::as_str), Some(".avif"));
        assert_eq!(image.get(8).map(String::as_str), Some(".3fr"));
        assert_eq!(image.last().map(String::as_str), Some(".tiff"));
        assert_eq!(keys(profile()).len(), 10);
        assert_eq!(get_supported_file_extensions().len(), 49 + 20);
    }
}
