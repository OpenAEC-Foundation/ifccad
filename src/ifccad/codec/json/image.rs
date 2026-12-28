use super::*;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

const DEFAULT_BRIGHTNESS: u8 = IfccadImage::DEFAULT_BRIGHTNESS;
const DEFAULT_CONTRAST: u8 = IfccadImage::DEFAULT_CONTRAST;

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ImageValue {
    source: String,
    origin: [f64; 3],
    pixel_x: [f64; 3],
    pixel_y: [f64; 3],
    size: [f64; 2],
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::dimension::present_option"
    )]
    clip: Option<ClipValue>,
    #[serde(default = "brightness", skip_serializing_if = "is_brightness")]
    brightness: u8,
    #[serde(default = "contrast", skip_serializing_if = "is_contrast")]
    contrast: u8,
    #[serde(default, skip_serializing_if = "is_no_fade")]
    fade: u8,
    #[serde(default = "yes", skip_serializing_if = "is_yes")]
    shown: bool,
    #[serde(default = "yes", skip_serializing_if = "is_yes")]
    shown_unaligned: bool,
    #[serde(default, skip_serializing_if = "is_no")]
    transparent: bool,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ClipValue {
    outline: IfccadClipOutline,
    #[serde(default, skip_serializing_if = "is_no")]
    inverted: bool,
    #[serde(default = "yes", skip_serializing_if = "is_yes")]
    enabled: bool,
}

fn brightness() -> u8 {
    DEFAULT_BRIGHTNESS
}
fn is_brightness(value: &u8) -> bool {
    *value == DEFAULT_BRIGHTNESS
}
fn contrast() -> u8 {
    DEFAULT_CONTRAST
}
fn is_contrast(value: &u8) -> bool {
    *value == DEFAULT_CONTRAST
}
fn is_no_fade(value: &u8) -> bool {
    *value == 0
}
fn yes() -> bool {
    true
}
fn is_yes(value: &bool) -> bool {
    *value
}
fn is_no(value: &bool) -> bool {
    !*value
}

pub(super) fn decode(
    attrs: &serde_json::Map<String, Value>,
    prefix: &str,
    path: &str,
) -> Result<IfccadEntityKind, IfccadReport> {
    if attrs.contains_key("ifccad::geom::placement") {
        return Err(super::validate::problem(format!(
            "{path} image placement belongs exclusively in the image"
        )));
    }
    let value: ImageValue = super::geometry::decode(&attrs["ifccad::image"], path)?;
    Ok(IfccadEntityKind::Image(Box::new(IfccadImage {
        source_id: IfccadExternalSourceId(super::validate::numbered(
            &value.source,
            &format!("{prefix}/externalSource/"),
        )?),
        origin: value.origin,
        pixel_x: value.pixel_x,
        pixel_y: value.pixel_y,
        size: value.size,
        clip: value.clip.map(|clip| IfccadImageClip {
            outline: clip.outline,
            inverted: clip.inverted,
            enabled: clip.enabled,
        }),
        brightness: value.brightness,
        contrast: value.contrast,
        fade: value.fade,
        shown: value.shown,
        shown_unaligned: value.shown_unaligned,
        transparent: value.transparent,
    })))
}

pub(super) fn encode(image: &IfccadImage, prefix: &str) -> Value {
    json!(ImageValue {
        source: format!("{prefix}/externalSource/{}", image.source_id.0),
        origin: image.origin,
        pixel_x: image.pixel_x,
        pixel_y: image.pixel_y,
        size: image.size,
        clip: image.clip.as_ref().map(|clip| ClipValue {
            outline: clip.outline.clone(),
            inverted: clip.inverted,
            enabled: clip.enabled,
        }),
        brightness: image.brightness,
        contrast: image.contrast,
        fade: image.fade,
        shown: image.shown,
        shown_unaligned: image.shown_unaligned,
        transparent: image.transparent,
    })
}
