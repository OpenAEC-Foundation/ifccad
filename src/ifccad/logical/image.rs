use super::*;
use crate::geometry_kernel::numeric::Interval;

/// A raster image from an external file, placed as a grid of pixels.
#[derive(Clone, Debug, PartialEq)]
pub struct IfccadImage {
    pub source_id: IfccadExternalSourceId,
    /// Lower left corner in the owner's XYZ coordinates.
    pub origin: [f64; 3],
    /// Step from one pixel to the next along a row.
    pub pixel_x: [f64; 3],
    /// Step from one row to the row above it.
    pub pixel_y: [f64; 3],
    /// Width and height in pixels.
    pub size: [f64; 2],
    pub clip: Option<IfccadImageClip>,
    /// Percentages, as shown to a user.
    pub brightness: u8,
    pub contrast: u8,
    pub fade: u8,
    /// Whether the picture itself is drawn, apart from its frame.
    pub shown: bool,
    /// Whether the picture is drawn when it is not aligned with the view.
    pub shown_unaligned: bool,
    /// Whether transparent pixels show what lies behind them.
    pub transparent: bool,
}

/// Outline in pixels from the upper left; the first pixel spans -0.5 to 0.5.
#[derive(Clone, Debug, PartialEq)]
pub struct IfccadImageClip {
    pub outline: IfccadClipOutline,
    pub inverted: bool,
    pub enabled: bool,
}

impl IfccadImage {
    pub const DEFAULT_BRIGHTNESS: u8 = 50;
    pub const DEFAULT_CONTRAST: u8 = 50;

    pub(super) fn validate_at(
        &self,
        document: &IfccadDocument,
        path: &str,
    ) -> Result<(), IfccadReport> {
        let error = |reason: &str| {
            Err(crate::ifccad::diagnostics::failure(
                "IFCCAD-IMAGE-001",
                path,
                reason,
            ))
        };
        if !document.external_sources.iter().any(|source| {
            source.id == self.source_id
                && matches!(source.source, IfccadExternalSourceContent::Image {})
        }) {
            return error("an image needs a drawing-local image source");
        }
        let finite = |v: &[f64; 3]| v.iter().all(|x| x.is_finite());
        if !finite(&self.origin) || !finite(&self.pixel_x) || !finite(&self.pixel_y) {
            return error("image placement must be finite");
        }
        if !self.size.iter().all(|v| v.is_finite() && *v >= 0.) {
            return error("image size must be finite and nonnegative");
        }
        if [self.brightness, self.contrast, self.fade]
            .iter()
            .any(|v| *v > 100)
        {
            return error("image brightness, contrast and fade are percentages");
        }
        if let Some(clip) = &self.clip {
            clip.outline.validate()?;
        }
        Ok(())
    }

    pub(super) fn bounds(&self) -> Option<IfccadBounds3d> {
        let along = |step: f64, count: f64| Interval::point(step).mul(Interval::point(count));
        let mut bounds = IfccadBounds3d {
            min: self.origin,
            max: self.origin,
        };
        for axis in 0..3 {
            let mut edge = Interval::point(self.origin[axis]);
            for side in [
                along(self.pixel_x[axis], self.size[0])?,
                along(self.pixel_y[axis], self.size[1])?,
            ] {
                edge = edge.add(Interval {
                    lower: side.lower.min(0.),
                    upper: side.upper.max(0.),
                })?;
            }
            bounds.min[axis] = edge.lower;
            bounds.max[axis] = edge.upper;
        }
        Some(bounds)
    }
}
