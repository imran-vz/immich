use std::process::Stdio;

use anyhow::{Context, anyhow, bail};
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde_json::Value;
use tokio::process::Command;

const LOG_TARGET: &str = "MediaRepository";
const EXIFTOOL: &str = "exiftool";
const SEP: &str = "\u{1f}";
const NUMERIC_TAGS: &[&str] = &[
    "*Duration*",
    "GPSAltitude",
    "GPSLatitude",
    "GPSLongitude",
    "GPSPosition",
    "GeolocationPosition",
    "Orientation",
];
const WRITE_EXIF_TAGS: &[&str] = &[
    "ExifImageWidth",
    "ExifImageHeight",
    "DateTimeOriginal",
    "ModifyDate",
    "TimeZone",
    "GPSLatitude",
    "GPSLongitude",
    "ProjectionType",
    "City",
    "Country",
    "Make",
    "Model",
    "LensModel",
    "Fnumber",
    "FocalLength",
    "ISO",
    "ExposureTime",
    "ProfileDescription",
    "ColorSpace",
    "Rating",
    "Orientation#",
];

#[derive(Debug, Clone, PartialEq)]
pub struct EmbeddedImage {
    pub tag: String,
    pub buffer: Vec<u8>,
    pub photometric_interpretation: Option<f64>,
}

async fn exiftool(args: Vec<String>) -> anyhow::Result<Vec<u8>> {
    let output = Command::new(EXIFTOOL)
        .args(&args)
        .stdin(Stdio::null())
        .kill_on_drop(true)
        .output()
        .await
        .context("could not start exiftool")?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        bail!("{}", stderr.trim());
    }
    Ok(output.stdout)
}

fn read_args(input: &str, tags: &[&str]) -> Vec<String> {
    let mut args: Vec<String> = [
        "-json",
        "-g1",
        "-a",
        "-n",
        "-b",
        "-PhotometricInterpretation",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect();
    args.extend(tags.iter().map(|tag| format!("-{tag}")));
    args.extend(["-api", "struct=1", "-api", "keepUTCTime"].map(str::to_owned));
    args.extend(NUMERIC_TAGS.iter().map(|tag| format!("-{tag}#")));
    args.extend(["-all".to_owned(), input.to_owned()]);
    args.extend(["-ignoreMinorErrors", "-use", "MWG"].map(str::to_owned));
    args
}

fn write_args(fields: Vec<String>, write_args: &[&str], target: &str) -> Vec<String> {
    let mut args: Vec<String> = ["-sep", SEP, "-E", "-api", "struct=2"]
        .into_iter()
        .map(str::to_owned)
        .collect();
    if fields.is_empty() {
        args.push("-FileName<FileName".to_owned());
    } else {
        args.extend(fields);
    }
    args.extend(write_args.iter().map(|arg| (*arg).to_owned()));
    args.push(target.to_owned());
    args.extend(["-ignoreMinorErrors", "-use", "MWG"].map(str::to_owned));
    args
}

fn decode_binary(value: &str) -> Vec<u8> {
    let data = value.strip_prefix("base64:").unwrap_or(value);
    STANDARD.decode(data.trim()).unwrap_or_default()
}

pub fn parse_embedded_images(output: &[u8], tags: &[&str]) -> anyhow::Result<Vec<EmbeddedImage>> {
    let parsed: Value =
        serde_json::from_slice(output).context("could not parse exiftool output")?;
    let result = parsed
        .as_array()
        .and_then(|items| items.first())
        .and_then(Value::as_object)
        .ok_or_else(|| anyhow!("exiftool returned no result"))?;
    let groups: Vec<&serde_json::Map<String, Value>> =
        result.values().filter_map(Value::as_object).collect();
    Ok(tags
        .iter()
        .flat_map(|tag| {
            groups.iter().filter_map(move |group| {
                let data = group.get(*tag)?.as_str()?;
                Some(EmbeddedImage {
                    tag: (*tag).to_owned(),
                    buffer: decode_binary(data),
                    photometric_interpretation: group
                        .get("PhotometricInterpretation")
                        .and_then(Value::as_f64),
                })
            })
        })
        .collect())
}

pub async fn get_embedded_images(input: &str, tags: &[&str]) -> anyhow::Result<Vec<EmbeddedImage>> {
    let output = exiftool(read_args(input, tags)).await?;
    parse_embedded_images(&output, tags)
}

fn js_number_text(value: &str) -> String {
    let number = immich_openapi::js::string_to_number(value);
    if number.is_finite() && number.fract() == 0.0 && number.abs() < 1e21 {
        format!("{}", number as i64)
    } else if number.is_nan() {
        "NaN".to_owned()
    } else {
        number.to_string()
    }
}

fn exif_fields(orientation: Option<&str>, colorspace: Option<&str>) -> Vec<String> {
    WRITE_EXIF_TAGS
        .iter()
        .map(|tag| {
            let value = match *tag {
                "ColorSpace" => colorspace.unwrap_or_default().to_owned(),
                "Orientation#" => orientation
                    .filter(|value| !value.is_empty())
                    .map(js_number_text)
                    .unwrap_or_default(),
                _ => String::new(),
            };
            format!("-{tag}={value}")
        })
        .collect()
}

pub async fn write_exif(orientation: Option<&str>, colorspace: Option<&str>, output: &str) -> bool {
    let args = write_args(
        exif_fields(orientation, colorspace),
        &["-overwrite_original"],
        output,
    );
    match exiftool(args).await {
        Ok(_) => true,
        Err(error) => {
            tracing::warn!(target: LOG_TARGET, "Could not write exif data to image: {error}");
            false
        }
    }
}

pub async fn copy_tag_group(tag_group: &str, source: &str, target: &str) -> bool {
    let copy = format!("-{tag_group}:all>{tag_group}:all");
    let args = write_args(
        Vec::new(),
        &["-TagsFromFile", source, &copy, "-overwrite_original"],
        target,
    );
    match exiftool(args).await {
        Ok(_) => true,
        Err(error) => {
            tracing::warn!(target: LOG_TARGET, "Could not copy tag data to image: {error}");
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_images_follow_tag_then_group_order() {
        let jpeg = STANDARD.encode([0xff, 0xd8, 0xff]);
        let output = format!(
            r#"[{{"SourceFile":"a.dng","IFD0":{{"PhotometricInterpretation":32803,"PreviewImage":"base64:{jpeg}"}},"SubIFD":{{"PhotometricInterpretation":6,"JpgFromRaw":"base64:{jpeg}","PreviewImage":"base64:{jpeg}"}}}}]"#
        );
        let images = parse_embedded_images(
            output.as_bytes(),
            &["JpgFromRaw2", "JpgFromRaw", "PreviewJXL", "PreviewImage"],
        )
        .unwrap_or_default();
        let summary: Vec<(&str, Option<f64>)> = images
            .iter()
            .map(|image| (image.tag.as_str(), image.photometric_interpretation))
            .collect();
        assert_eq!(
            summary,
            vec![
                ("JpgFromRaw", Some(6.0)),
                ("PreviewImage", Some(32803.0)),
                ("PreviewImage", Some(6.0)),
            ]
        );
        assert_eq!(images[0].buffer, vec![0xff, 0xd8, 0xff]);
    }

    #[test]
    fn write_exif_clears_unset_tags_like_exiftool_vendored() {
        let fields = exif_fields(Some("6"), None);
        assert_eq!(fields.len(), 21);
        assert_eq!(fields[0], "-ExifImageWidth=");
        assert_eq!(fields[18], "-ColorSpace=");
        assert_eq!(fields[20], "-Orientation#=6");
        let args = write_args(fields, &["-overwrite_original"], "/x.jpeg");
        assert_eq!(&args[..5], &["-sep", SEP, "-E", "-api", "struct=2"]);
        assert_eq!(
            &args[args.len() - 5..],
            &[
                "-overwrite_original",
                "/x.jpeg",
                "-ignoreMinorErrors",
                "-use",
                "MWG"
            ]
        );
    }

    #[test]
    fn copy_tag_group_uses_a_placeholder_field() {
        let args = write_args(
            Vec::new(),
            &[
                "-TagsFromFile",
                "/a",
                "-XMP-GPano:all>XMP-GPano:all",
                "-overwrite_original",
            ],
            "/b",
        );
        assert_eq!(args[5], "-FileName<FileName");
        assert_eq!(args[6], "-TagsFromFile");
    }
}
