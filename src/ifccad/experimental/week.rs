//! Pin only the CAD declarations used by this reader. Other domains can evolve
//! independently. Never infer support from the spelling of a release URL.
use super::{Error, Value};
use std::sync::LazyLock;

pub(super) static DEFINITIONS: LazyLock<Value> = LazyLock::new(|| {
    let mut schema: Value =
        serde_json::from_str(include_str!("../../../schemas/drafts/ifccad-week.ifcx"))
            .expect("pinned CAD declarations");
    schema["schemas"].take()
});

/// A checked local OpenAEC schema. Default selects the development snapshot.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WeekSchema(Option<String>);

impl WeekSchema {
    /// Check a local copy of openaec.ifcx before using a numbered release.
    /// No network fetch takes place. The caller selects the trusted release asset.
    pub fn from_ifcx(bytes: &[u8]) -> Result<Self, Error> {
        let schema = super::super::source::compose(bytes, Default::default())?;
        let header = &schema["header"];
        let version = header["dataVersion"].as_str().unwrap_or_default();
        let selected = if version == "ontwikkeling" {
            Self::default()
        } else {
            let mut fields = version.split('.').map(|s| s.parse::<u32>().ok());
            let (Some(Some(year)), Some(Some(week)), Some(Some(patch)), None) =
                (fields.next(), fields.next(), fields.next(), fields.next())
            else {
                return Err(Error::Graph("invalid schema week".into()));
            };
            if !(1..=53).contains(&week)
                || !(1000..=9999).contains(&year)
                || (year, week, patch) <= (2026, 52, 1)
                || version != format!("{year}.{week}.{patch}")
            {
                return Err(Error::Graph("invalid or pre-UUID schema week".into()));
            }
            Self(Some(format!("https://github.com/OpenAEC-Foundation/ifcx-schema/releases/download/v{version}/openaec.ifcx")))
        };
        if header["id"] != selected.uri()
            || header["ifcxVersion"] != "ifcx_alpha"
            || header.get("openaecSchema").is_some_and(|v| v != version)
            || !schema["data"].as_array().is_some_and(Vec::is_empty)
            || !schema["imports"].as_array().is_some_and(Vec::is_empty)
        {
            return Err(Error::Graph(
                "invalid OpenAEC schema header or content".into(),
            ));
        }
        for (name, definition) in DEFINITIONS.as_object().unwrap() {
            if schema["schemas"].get(name) != Some(definition) {
                return Err(Error::Graph(format!("incompatible declaration {name}")));
            }
        }
        Ok(selected)
    }

    pub fn uri(&self) -> &str {
        self.0
            .as_deref()
            .unwrap_or("urn:openaec:schema:ontwikkeling")
    }
}
