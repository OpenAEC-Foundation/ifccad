//! Experimental IFCCAD drawing profile using IFCX.
//!
//! The model uses neutral geometric validation and coordinate-unit types.
//! IFCX composition, nodes, schema imports and CAD attributes stay in this module.
//!
//! The native reader returns a CAD projection and a [`LoadedIfccadGraph`] with
//! the complete immutable source. [`IfccadDocument::ifcx`] keeps the additional
//! content of the file editable. Content bound to persistent UUIDs is saved with
//! the JSON adapter [`experimental::UuidContext`].
//!
//! ```
//! use ifccad::{load_ifccad_bytes, validate_ifccad_document,
//!     encode_ifccad_document};
//! # fn edit(bytes: &[u8]) -> Result<(), Box<dyn std::error::Error>> {
//! let (source, mut document) = load_ifccad_bytes(bytes, Default::default())?.into_parts();
//! document.model.entities.reverse();
//! validate_ifccad_document(&document)?;
//! let profile_bytes = encode_ifccad_document(&document)?;
//! // Original download retains all source information; profile encoding is separate.
//! let original_bytes = source.source_bytes();
//! # let _ = (profile_bytes, original_bytes);
//! # Ok(())
//! # }
//! ```
//!
//! Add an empty, unsized sheet without inventing a physical paper format:
//! ```
//! use ifccad::{load_ifccad_bytes, encode_ifccad_document,
//!     IfccadPaperLayout};
//! # fn add_sheet(bytes: &[u8]) -> Result<(), Box<dyn std::error::Error>> {
//! let mut document = load_ifccad_bytes(bytes, Default::default())?.into_document();
//! let id = document.id_counters.allocate_layout_id()?;
//! let tab_index = u32::try_from(document.paper_layouts.len() + 1)?;
//! document.paper_layouts.push(IfccadPaperLayout {
//!     annotation_state: None,
//!     canvas: None, bounds_quality: None, bounds: None,
//!     id, name: "New sheet".into(), tab_index,
//!     settings: Default::default(), entities: vec![],
//! });
//! let encoded = encode_ifccad_document(&document)?;
//! # let _ = encoded;
//! # Ok(())
//! # }
//! ```

mod codec;
mod diagnostics;
mod drawing;
pub use drawing::*;
mod encode;
pub mod experimental;
mod logical;
mod profile;
mod read;
mod source;
mod storage;
pub use encode::{encode_ifccad_cbor_document, IfccadCborEncodeError};
#[cfg(feature = "ifccad-cbor-zstd")]
pub use encode::{
    encode_ifccad_cbor_zstd_document, IfccadCborZstdEncodeError, IfccadCborZstdEncodeOptions,
};
pub use encode::{encode_ifccad_document, IfccadEncodeError};
pub use logical::*;
pub(crate) use profile::PROFILE_URI;
pub use read::{load_ifccad_bytes, IfccadReadError, IfccadReadOptions, ValidatedIfccad};
pub use read::{
    load_ifccad_cbor_bytes, IfccadCborReadError, IfccadCborReadLimits, IfccadCborReadOptions,
    ValidatedIfccadCbor,
};
#[cfg(feature = "ifccad-cbor-zstd")]
pub use read::{
    load_ifccad_cbor_zstd_bytes, IfccadCborZstdReadError, IfccadCborZstdReadLimits,
    IfccadCborZstdReadOptions,
};
pub use source::LoadedIfccadGraph;
pub use storage::{load_ifccad_cbor_file, EncodedIfccadCbor, IfccadCborOpenError};
#[cfg(feature = "ifccad-cbor-zstd")]
pub use storage::{load_ifccad_cbor_zstd_file, EncodedIfccadCborZstd, IfccadCborZstdOpenError};
pub use storage::{load_ifccad_file, EncodedIfccad, IfccadOpenError, IfccadWriteError};
/// How repeated IFCX node paths are composed before CAD validation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum IfccadCompositionPolicy {
    /// Merge keyed node fields in file order; later values win.
    #[default]
    LaterWins,
    /// Reject a repeated field or key when its value differs.
    RejectConflicts,
}

/// Errors found while loading or writing the experimental profile.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("IFCCAD validation failed: {errors:?}")]
pub struct IfccadReport {
    /// Core-generated validation messages contain a stable IFCCAD rule ID,
    /// a source or logical component location, and the original error detail.
    pub errors: Vec<String>,
}

impl IfccadReport {
    pub(crate) fn one(message: impl Into<String>) -> Self {
        Self {
            errors: vec![message.into()],
        }
    }
}

// Independent public paths for shared ID-free layout output values.
pub use crate::plot_kernel::{
    LayoutMedia as IfccadLayoutMedia, LayoutOutputSettings as IfccadLayoutSettings,
    MediaUnit as IfccadMediaUnit, PlotSettings as IfccadPlotSettings,
    PlotStyleMode as IfccadPlotStyleMode,
};
