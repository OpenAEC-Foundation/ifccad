use super::*;

record!(IfccadInstanceClip;
0 => boundary: IfccadClipBoundary = None,
1 => placement: IfccadClipPlacement = None,
2 => enabled: bool = Some(true),
3 => front_clip: Option<f64> = Some(None),
4 => back_clip: Option<f64> = Some(None),
);
record!(IfccadInvertedClipBoundary;
0 => outline: IfccadClipOutline = None,
1 => filter_ring: Vec<[f64;2]> = None,
2 => cad_user_boundary: Vec<[f64;3]> = None,
3 => cad_comparison_boundary: Vec<[f64;3]> = None,
);
record!(IfccadAffinePlacement; 0 => factors: Vec<IfccadAffineFactor> = None,);
record!(IfccadAffineFactor;
0 => transform: IfccadAffineTransform = None,
1 => operation: IfccadAffineOperation = None,
);
record!(IfccadAffineTransform;
0 => origin: [f64;3] = None,
1 => u_axis: [f64;3] = None,
2 => v_axis: [f64;3] = None,
3 => w_axis: [f64;3] = None,
);
unit_enum!(IfccadAffineOperation; 0 => Forward, 1 => Inverse);
unit_enum!(IfccadClipFrameMode; 0 => Hidden, 1 => DisplayAndPlot, 2 => DisplayOnly);

impl CborValue for IfccadClipOutline {
    #[cfg(test)]
    fn registered_codes() -> &'static [(u64, &'static str)] {
        &[(0, "Rectangle"), (1, "Polygon")]
    }
    fn encode(&self, w: &mut CborWriter) -> Result<(), IfccadCborEncodeError> {
        w.map(2)?;
        w.u64(0)?;
        w.u64(match self {
            Self::Rectangle { .. } => 0,
            Self::Polygon { .. } => 1,
        })?;
        w.u64(1)?;
        w.map(1)?;
        w.u64(0)?;
        match self {
            Self::Rectangle { corners } => corners.encode(w),
            Self::Polygon { vertices } => vertices.encode(w),
        }
    }
    fn decode(r: &mut CborReader<'_>) -> Result<Self, IfccadCborReadError> {
        let mut f = RecordFields::new(r, &[(0, "kind"), (1, "body")])?;
        let code: u64 = f.take(0, None)?;
        let body = f.span(1)?;
        f.finish()?;
        let names = match code {
            0 => &[(0, "corners")][..],
            1 => &[(0, "vertices")][..],
            _ => return Err(r.error("unknown clip outline")),
        };
        let mut b = RecordFields::new(&body, names)?;
        let value = match code {
            0 => Self::Rectangle {
                corners: b.take(0, None)?,
            },
            1 => Self::Polygon {
                vertices: b.take(0, None)?,
            },
            _ => unreachable!(),
        };
        b.finish()?;
        Ok(value)
    }
    fn exact(&self, o: &Self) -> bool {
        match (self, o) {
            (Self::Rectangle { corners: a }, Self::Rectangle { corners: b }) => a.exact(b),
            (Self::Polygon { vertices: a }, Self::Polygon { vertices: b }) => a.exact(b),
            _ => false,
        }
    }
}

impl CborValue for IfccadClipBoundary {
    #[cfg(test)]
    fn registered_codes() -> &'static [(u64, &'static str)] {
        &[(0, "Regular"), (1, "Inverted")]
    }
    fn encode(&self, w: &mut CborWriter) -> Result<(), IfccadCborEncodeError> {
        w.map(2)?;
        w.u64(0)?;
        w.u64(match self {
            Self::Regular(_) => 0,
            Self::Inverted(_) => 1,
        })?;
        w.u64(1)?;
        match self {
            Self::Regular(v) => {
                w.map(1)?;
                w.u64(0)?;
                v.encode(w)
            }
            Self::Inverted(v) => {
                w.map(1)?;
                w.u64(0)?;
                v.encode(w)
            }
        }
    }
    fn decode(r: &mut CborReader<'_>) -> Result<Self, IfccadCborReadError> {
        let mut f = RecordFields::new(r, &[(0, "kind"), (1, "body")])?;
        let code: u64 = f.take(0, None)?;
        let body = f.span(1)?;
        f.finish()?;
        match code {
            0 => {
                let mut b = RecordFields::new(&body, &[(0, "value_0")])?;
                let value = Self::Regular(b.take(0, None)?);
                b.finish()?;
                Ok(value)
            }
            1 => {
                let mut b = RecordFields::new(&body, &[(0, "value_0")])?;
                let value = Self::Inverted(b.take(0, None)?);
                b.finish()?;
                Ok(value)
            }
            _ => Err(r.error("unknown clip boundary")),
        }
    }
    fn exact(&self, o: &Self) -> bool {
        match (self, o) {
            (Self::Regular(a), Self::Regular(b)) => a.exact(b),
            (Self::Inverted(a), Self::Inverted(b)) => a.exact(b),
            _ => false,
        }
    }
}

impl CborValue for IfccadClipPlacement {
    #[cfg(test)]
    fn registered_codes() -> &'static [(u64, &'static str)] {
        &[(0, "Rigid"), (1, "Affine")]
    }
    fn encode(&self, w: &mut CborWriter) -> Result<(), IfccadCborEncodeError> {
        w.map(2)?;
        w.u64(0)?;
        w.u64(match self {
            Self::Rigid(_) => 0,
            Self::Affine(_) => 1,
        })?;
        w.u64(1)?;
        match self {
            Self::Rigid(v) => {
                w.map(1)?;
                w.u64(0)?;
                v.encode(w)
            }
            Self::Affine(v) => {
                w.map(1)?;
                w.u64(0)?;
                v.encode(w)
            }
        }
    }
    fn decode(r: &mut CborReader<'_>) -> Result<Self, IfccadCborReadError> {
        let mut f = RecordFields::new(r, &[(0, "kind"), (1, "body")])?;
        let code: u64 = f.take(0, None)?;
        let body = f.span(1)?;
        f.finish()?;
        match code {
            0 => {
                let mut b = RecordFields::new(&body, &[(0, "value_0")])?;
                let value = Self::Rigid(b.take(0, None)?);
                b.finish()?;
                Ok(value)
            }
            1 => {
                let mut b = RecordFields::new(&body, &[(0, "value_0")])?;
                let value = Self::Affine(b.take(0, None)?);
                b.finish()?;
                Ok(value)
            }
            _ => Err(r.error("unknown clip placement")),
        }
    }
    fn exact(&self, o: &Self) -> bool {
        match (self, o) {
            (Self::Rigid(a), Self::Rigid(b)) => a.exact(b),
            (Self::Affine(a), Self::Affine(b)) => a.exact(b),
            _ => false,
        }
    }
}
