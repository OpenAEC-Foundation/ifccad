//! Scalar file-resource references, independent of any CAD runtime or codec.

/// Identity in an owning drawing's external file registry.
///
/// A reference does not resolve a file or infer identity from its location.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize,
)]
#[serde(transparent)]
pub struct ExternalSourceId(pub u64);
