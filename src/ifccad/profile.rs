//! The published profiles whose files this version reads.
use serde_json::{Map, Value};
use std::sync::LazyLock;

pub(crate) const PROFILE_URI: &str = "urn:example:ifccad:0.16.0";
pub(crate) const PROFILE_VERSION: &str = "0.16.0";

/// The CBOR mapping revisions of [`PROFILES`], oldest first.
pub(crate) const MAPPING_REVISIONS: std::ops::RangeInclusive<u32> = 15..=16;

/// A profile only adds to the one before it, so files of every profile listed
/// here are read by the rules of the last.
static PROFILES: LazyLock<[Profile; 2]> = LazyLock::new(|| {
    [
        Profile::new(
            "0.15.0",
            "urn:example:ifccad:0.15.0",
            include_str!("../../schemas/ifccad/ifccad-profile-0.15.0.ifcx"),
        ),
        Profile::new(
            PROFILE_VERSION,
            PROFILE_URI,
            include_str!("../../schemas/ifccad/ifccad-profile-0.16.0.ifcx"),
        ),
    ]
});

struct Profile {
    version: &'static str,
    uri: &'static str,
    schemas: Map<String, Value>,
}

impl Profile {
    fn new(version: &'static str, uri: &'static str, module: &str) -> Self {
        let mut module: Value =
            serde_json::from_str(module).expect("the built-in schema module is JSON");
        let Value::Object(schemas) = module["schemas"].take() else {
            unreachable!("the built-in schema module has schemas")
        };
        Self {
            version,
            uri,
            schemas,
        }
    }
}

pub(crate) fn is_version(version: &str) -> bool {
    PROFILES.iter().any(|profile| profile.version == version)
}

pub(crate) fn is_profile(import: &Value) -> bool {
    PROFILES.iter().any(|profile| import["uri"] == profile.uri)
}

pub(crate) fn defines(attribute: &str) -> bool {
    PROFILES
        .iter()
        .any(|profile| profile.schemas.contains_key(attribute))
}

/// Whether a file with these imports and schemas says what `attribute` is the
/// way one of the profiles does.
pub(crate) fn is_declared(
    attribute: &str,
    imports: &[Value],
    schemas: &Map<String, Value>,
) -> bool {
    let declared = schemas.get(attribute);
    PROFILES.iter().any(|profile| {
        profile.schemas.get(attribute).is_some_and(|definition| {
            declared.map_or_else(
                || imports.iter().any(|import| import["uri"] == profile.uri),
                |declared| declared == definition,
            )
        })
    })
}
