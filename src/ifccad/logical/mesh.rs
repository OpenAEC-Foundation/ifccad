use super::*;
use serde::{Deserialize, Serialize};

/// Faces over shared vertices in the owner's XYZ coordinates.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct IfccadMesh {
    pub vertices: Vec<[f64; 3]>,
    /// Each face lists its vertices, by index, around its boundary.
    pub faces: Vec<Vec<u32>>,
    /// Catmull-Clark steps applied for display; zero shows the faces as stored.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub subdivision_level: u32,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub creases: Vec<IfccadMeshCrease>,
}

/// An edge that subdivision keeps sharp.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IfccadMeshCrease {
    pub edge: [u32; 2],
    /// The number of subdivision steps the edge stays sharp; absent means always.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::dimension::present_option"
    )]
    pub sharpness: Option<f64>,
}

fn is_zero(level: &u32) -> bool {
    *level == 0
}

impl IfccadMesh {
    pub(super) fn validate_at(&self, path: &str) -> Result<(), IfccadReport> {
        let error = |reason: &str| {
            Err(crate::ifccad::diagnostics::failure(
                "IFCCAD-MESH-001",
                path,
                reason,
            ))
        };
        let known = |index: &u32| (*index as usize) < self.vertices.len();
        if self.vertices.iter().flatten().any(|v| !v.is_finite()) {
            return error("mesh vertices must be finite");
        }
        if self.faces.iter().any(|face| face.len() < 3) {
            return error("a mesh face needs at least three vertices");
        }
        if !self.faces.iter().flatten().all(known) {
            return error("a mesh face refers to a missing vertex");
        }
        if !self.creases.iter().all(|c| {
            c.edge.iter().all(known)
                && c.edge[0] != c.edge[1]
                && c.sharpness.is_none_or(|s| s.is_finite() && s >= 0.)
        }) {
            return error("a mesh crease needs two existing vertices and a nonnegative sharpness");
        }
        Ok(())
    }

    /// Subdivision stays within the hull of the stored vertices.
    pub(super) fn bounds(&self) -> Option<IfccadBounds3d> {
        enclose(self.vertices.iter().copied())
    }
}

fn enclose(points: impl Iterator<Item = [f64; 3]>) -> Option<IfccadBounds3d> {
    points
        .map(|p| IfccadBounds3d { min: p, max: p })
        .reduce(|a, b| IfccadBounds3d {
            min: std::array::from_fn(|i| a.min[i].min(b.min[i])),
            max: std::array::from_fn(|i| a.max[i].max(b.max[i])),
        })
}
