use super::*;

const XREF_FIELDS: &[(u64, &str)] = &[
    (0, "source_id"),
    (1, "transform"),
    (3, "reference_type"),
    (4, "clip"),
    (5, "ifc_definition_id"),
];

impl CborValue for IfccadXref {
    #[cfg(test)]
    fn registered_codes() -> &'static [(u64, &'static str)] {
        XREF_FIELDS
    }

    fn encode(&self, w: &mut CborWriter) -> Result<(), IfccadCborEncodeError> {
        let overlay = self.reference_type == IfccadXrefReferenceType::Overlay;
        w.map(2 + u64::from(overlay) + u64::from(self.clip.is_some()))?;
        if let IfccadXrefTarget::Drawing(id) = self.target {
            w.u64(0)?;
            id.encode(w)?;
        }
        w.u64(1)?;
        self.transform.encode(w)?;
        if overlay {
            w.u64(3)?;
            self.reference_type.encode(w)?;
        }
        if let Some(clip) = &self.clip {
            w.u64(4)?;
            clip.encode(w)?;
        }
        if let IfccadXrefTarget::IfcView(id) = self.target {
            w.u64(5)?;
            id.encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut CborReader<'_>) -> Result<Self, IfccadCborReadError> {
        let mut fields = RecordFields::new(r, XREF_FIELDS)?;
        let source = fields.take(0, Some(None))?;
        let definition = fields.take(5, Some(None))?;
        let target = match (source, definition) {
            (Some(id), None) => IfccadXrefTarget::Drawing(id),
            (None, Some(id)) => IfccadXrefTarget::IfcView(id),
            _ => return Err(r.error("XREF requires exactly one drawing source or IFC definition")),
        };
        let value = Self {
            target,
            transform: fields.take(1, None)?,
            reference_type: fields.take(3, Some(IfccadXrefReferenceType::Attach))?,
            clip: fields.take(4, Some(None))?,
        };
        fields.finish()?;
        Ok(value)
    }

    fn exact(&self, other: &Self) -> bool {
        self.target == other.target
            && self.transform.exact(&other.transform)
            && self.reference_type == other.reference_type
            && self.clip.exact(&other.clip)
    }
}

macro_rules! id {
    ($name:ty) => {
        impl CborValue for $name {
            fn encode(&self, w: &mut CborWriter) -> Result<(), IfccadCborEncodeError> {
                self.0.encode(w)
            }
            fn decode(r: &mut CborReader<'_>) -> Result<Self, IfccadCborReadError> {
                Ok(Self(u64::decode(r)?))
            }
            fn exact(&self, other: &Self) -> bool {
                self == other
            }
        }
    };
}
id!(IfccadIfcViewId);
id!(IfccadIfcXrefDefinitionId);

record!(IfccadIfcView;
0 => id: IfccadIfcViewId = None,
1 => source_id: IfccadExternalSourceId = None,
2 => kind: IfccadIfcViewKind = None,
3 => storey_global_id: Option<String> = Some(None),
4 => cut_offset_m: f64 = None,
5 => depth_m: f64 = None,
);
record!(IfccadIfcXrefDefinition;
0 => id: IfccadIfcXrefDefinitionId = None,
1 => view_id: IfccadIfcViewId = None,
2 => method: IfccadIfcXrefMethod = None,
3 => reload_choice: Option<IfccadIfcXrefReloadChoice> = Some(None),
4 => continuity: Option<IfccadIfcContinuity> = Some(None),
);
record!(IfccadIfcContinuity;
0 => format: IfccadIfcContinuityFormat = None,
1 => generation: u32 = None,
2 => token: String = None,
3 => bytes: Vec<u8> = None,
);

unit_enum!(IfccadIfcViewKind; 0 => DownwardPlan);
unit_enum!(IfccadIfcXrefMethod; 0 => LegacyV1, 1 => LegacyV2, 2 => Tracked);
unit_enum!(IfccadIfcXrefReloadChoice; 0 => Legacy, 1 => Current);
unit_enum!(IfccadIfcContinuityFormat; 0 => Ocs);
