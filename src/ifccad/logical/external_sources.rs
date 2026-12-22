//! Drawing-local external identities. Validation never resolves a source.
use super::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

pub use crate::resource_reference::ExternalSourceId as IfccadExternalSourceId;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase", deny_unknown_fields)]
pub enum IfccadExternalSourceLocation {
    UriReference {
        uri: String,
    },
    SearchFileName {
        #[serde(rename = "fileName")]
        file_name: String,
    },
}

impl IfccadExternalSourceLocation {
    /// Check intrinsic syntax without filesystem or network access.
    pub fn validate(&self) -> Result<(), IfccadReport> {
        let valid = match self {
            Self::UriReference { uri } => {
                !uri.is_empty() && uriparse::URIReference::try_from(uri.as_str()).is_ok()
            }
            Self::SearchFileName { file_name } => {
                !file_name.is_empty()
                    && file_name != "."
                    && file_name != ".."
                    && !file_name
                        .chars()
                        .any(|c| matches!(c, '/' | '\\' | ':' | '\0'))
            }
        };
        if valid {
            Ok(())
        } else {
            Err(crate::ifccad::diagnostics::failure(
                "IFCCAD-EXTERNAL-001",
                "/location",
                "invalid external source location",
            ))
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct IfccadExternalSource {
    pub id: IfccadExternalSourceId,
    pub name: String,
    pub location: IfccadExternalSourceLocation,
    /// Original CAD spelling; only `location` identifies the requested file.
    pub cad_path_spelling: Option<String>,
    pub source: IfccadExternalSourceContent,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "format", rename_all = "camelCase", deny_unknown_fields)]
pub enum IfccadExternalSourceContent {
    Dwg {
        #[serde(rename = "basePoint")]
        base_point: [f64; 3],
        #[serde(
            rename = "insertionUnit",
            default,
            skip_serializing_if = "Option::is_none",
            deserialize_with = "crate::dimension::present_option"
        )]
        insertion_unit: Option<String>,
        #[serde(
            rename = "fingerprintGuid",
            default,
            skip_serializing_if = "Option::is_none",
            deserialize_with = "crate::dimension::present_option"
        )]
        fingerprint_guid: Option<String>,
    },
    Dxf {
        #[serde(rename = "basePoint")]
        base_point: [f64; 3],
        #[serde(
            rename = "insertionUnit",
            default,
            skip_serializing_if = "Option::is_none"
        )]
        insertion_unit: Option<String>,
        #[serde(
            rename = "fingerprintGuid",
            default,
            skip_serializing_if = "Option::is_none"
        )]
        fingerprint_guid: Option<String>,
    },
    Ifccad {
        #[serde(rename = "basePoint")]
        base_point: [f64; 3],
        #[serde(
            rename = "insertionUnit",
            default,
            skip_serializing_if = "Option::is_none"
        )]
        insertion_unit: Option<String>,
    },
    Ifc {
        #[serde(rename = "projectGlobalId")]
        project_global_id: String,
    },
    Shx {},
    Font {},
    Ctb {
        #[serde(
            default,
            skip_serializing_if = "Option::is_none",
            deserialize_with = "crate::dimension::present_option"
        )]
        sha256: Option<String>,
    },
    Stb {
        #[serde(
            default,
            skip_serializing_if = "Option::is_none",
            deserialize_with = "crate::dimension::present_option"
        )]
        sha256: Option<String>,
    },
    DataFile {},
    Image {},
}

/// Declared source format, independent of the locator's filename extension.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IfccadExternalSourceFormat {
    Dwg,
    Dxf,
    Ifccad,
    Ifc,
    Shx,
    Font,
    Ctb,
    Stb,
    DataFile,
    Image,
}

impl IfccadExternalSourceContent {
    pub fn format(&self) -> IfccadExternalSourceFormat {
        match self {
            Self::Dwg { .. } => IfccadExternalSourceFormat::Dwg,
            Self::Dxf { .. } => IfccadExternalSourceFormat::Dxf,
            Self::Ifccad { .. } => IfccadExternalSourceFormat::Ifccad,
            Self::Ifc { .. } => IfccadExternalSourceFormat::Ifc,
            Self::Shx {} => IfccadExternalSourceFormat::Shx,
            Self::Font {} => IfccadExternalSourceFormat::Font,
            Self::Ctb { .. } => IfccadExternalSourceFormat::Ctb,
            Self::Stb { .. } => IfccadExternalSourceFormat::Stb,
            Self::DataFile {} => IfccadExternalSourceFormat::DataFile,
            Self::Image {} => IfccadExternalSourceFormat::Image,
        }
    }

    /// Drawing anchor; non-geometric resources have no base point.
    pub fn base_point(&self) -> Option<[f64; 3]> {
        match self {
            Self::Dwg { base_point, .. }
            | Self::Dxf { base_point, .. }
            | Self::Ifccad { base_point, .. } => Some(*base_point),
            Self::Ifc { .. }
            | Self::Shx {}
            | Self::Font {}
            | Self::Ctb { .. }
            | Self::Stb { .. }
            | Self::DataFile {}
            | Self::Image {} => None,
        }
    }

    pub fn insertion_unit(&self) -> Option<&str> {
        match self {
            Self::Dwg { insertion_unit, .. }
            | Self::Dxf { insertion_unit, .. }
            | Self::Ifccad { insertion_unit, .. } => insertion_unit.as_deref(),
            Self::Ifc { .. }
            | Self::Shx {}
            | Self::Font {}
            | Self::Ctb { .. }
            | Self::Stb { .. }
            | Self::DataFile {}
            | Self::Image {} => None,
        }
    }

    pub fn fingerprint_guid(&self) -> Option<&str> {
        match self {
            Self::Dwg {
                fingerprint_guid, ..
            }
            | Self::Dxf {
                fingerprint_guid, ..
            } => fingerprint_guid.as_deref(),
            Self::Ifccad { .. }
            | Self::Ifc { .. }
            | Self::Shx {}
            | Self::Font {}
            | Self::Ctb { .. }
            | Self::Stb { .. }
            | Self::DataFile {}
            | Self::Image {} => None,
        }
    }

    pub fn sha256(&self) -> Option<&str> {
        match self {
            Self::Ctb { sha256 } | Self::Stb { sha256 } => sha256.as_deref(),
            _ => None,
        }
    }
}

fn canonical_guid(s: &str) -> bool {
    s.len() == 36
        && s.bytes().enumerate().all(|(i, b)| {
            if matches!(i, 8 | 13 | 18 | 23) {
                b == b'-'
            } else {
                b.is_ascii_digit() || (b'a'..=b'f').contains(&b)
            }
        })
}

/// Normalize a valid DWG UUID spelling for native storage; absent/invalid text
/// has no inferred identity. This does not generate a new source identity.
pub fn normalize_ifccad_fingerprint_guid(value: &str) -> Option<String> {
    let value = value
        .strip_prefix('{')
        .and_then(|v| v.strip_suffix('}'))
        .unwrap_or(value);
    let value = value.to_ascii_lowercase();
    canonical_guid(&value).then_some(value)
}

impl IfccadExternalSource {
    /// Check one source intrinsically without resolving external bytes.
    pub fn validate(&self) -> Result<(), IfccadReport> {
        self.location.validate()?;
        if self.name.is_empty()
            || self.name.contains('\0')
            || self
                .cad_path_spelling
                .as_ref()
                .is_some_and(|v| v.is_empty() || v.contains('\0'))
            || self
                .source
                .base_point()
                .is_some_and(|p| !p.iter().all(|v| v.is_finite()))
            || self.source.sha256().is_some_and(|s| {
                s.len() != 64
                    || !s
                        .bytes()
                        .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
            })
            || self
                .source
                .insertion_unit()
                .is_some_and(|v| !super::document_validation::unit(v))
            || self
                .source
                .fingerprint_guid()
                .is_some_and(|v| !canonical_guid(v))
            || matches!(&self.source, IfccadExternalSourceContent::Ifc { project_global_id }
                if !super::ifc_xref::valid_ifc_id(project_global_id))
        {
            return Err(crate::ifccad::diagnostics::failure(
                "IFCCAD-EXTERNAL-001",
                "/externalSource",
                "invalid external source",
            ));
        }
        Ok(())
    }
}

pub(super) fn validate(document: &IfccadDocument) -> Result<(), IfccadReport> {
    let mut ids = BTreeSet::new();
    for source in &document.external_sources {
        let path = format!(
            "/cad/d{}/externalSource/{}",
            document.drawing_id, source.id.0
        );
        source
            .validate()
            .map_err(|r| crate::ifccad::diagnostics::context(r, "IFCCAD-EXTERNAL-001", &path))?;
        if !ids.insert(source.id) {
            return Err(crate::ifccad::diagnostics::failure(
                "IFCCAD-EXTERNAL-001",
                &path,
                "duplicate external source identity",
            ));
        }
    }
    Ok(())
}

pub(super) fn validate_font_sources(
    document: &IfccadDocument,
    primary: Option<IfccadExternalSourceId>,
    big: Option<IfccadExternalSourceId>,
    path: &str,
) -> Result<(), IfccadReport> {
    for (field, id, primary_role) in [
        ("primarySource", primary, true),
        ("bigFontSource", big, false),
    ] {
        let Some(id) = id else {
            continue;
        };
        let valid = document
            .external_sources
            .iter()
            .find(|s| s.id == id)
            .is_some_and(|s| {
                matches!(s.source, IfccadExternalSourceContent::Shx {})
                    || primary_role && matches!(s.source, IfccadExternalSourceContent::Font {})
            });
        if !valid {
            return Err(crate::ifccad::diagnostics::failure(
                "IFCCAD-EXTERNAL-001",
                &format!("{path}/{field}"),
                "missing or incompatible drawing-local font source",
            ));
        }
    }
    Ok(())
}
