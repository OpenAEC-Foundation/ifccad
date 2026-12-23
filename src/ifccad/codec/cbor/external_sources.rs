use super::*;

record!(IfccadExternalSource;
0 => id: IfccadExternalSourceId = None,
1 => name: String = None,
2 => location: IfccadExternalSourceLocation = None,
3 => source: IfccadExternalSourceContent = None,
4 => cad_path_spelling: Option<String> = Some(None),
);
impl CborValue for IfccadExternalSourceId {
    fn encode(&self, w: &mut CborWriter) -> Result<(), IfccadCborEncodeError> {
        self.0.encode(w)
    }
    fn decode(r: &mut CborReader<'_>) -> Result<Self, IfccadCborReadError> {
        Ok(Self(u64::decode(r)?))
    }
    fn exact(&self, o: &Self) -> bool {
        self == o
    }
}

impl CborValue for IfccadExternalSourceLocation {
    #[cfg(test)]
    fn registered_codes() -> &'static [(u64, &'static str)] {
        &[(0, "UriReference"), (1, "SearchFileName")]
    }
    fn encode(&self, w: &mut CborWriter) -> Result<(), IfccadCborEncodeError> {
        let (code, text) = match self {
            Self::UriReference { uri } => (0, uri),
            Self::SearchFileName { file_name } => (1, file_name),
        };
        w.map(2)?;
        w.u64(0)?;
        w.u64(code)?;
        w.u64(1)?;
        w.map(1)?;
        w.u64(0)?;
        text.encode(w)
    }
    fn decode(r: &mut CborReader<'_>) -> Result<Self, IfccadCborReadError> {
        let mut f = RecordFields::new(r, &[(0, "kind"), (1, "body")])?;
        let code: u64 = f.take(0, None)?;
        let body = f.span(1)?;
        f.finish()?;
        let mut b = RecordFields::new(&body, &[(0, "value_0")])?;
        let text = b.take(0, None)?;
        b.finish()?;
        match code {
            0 => Ok(Self::UriReference { uri: text }),
            1 => Ok(Self::SearchFileName { file_name: text }),
            _ => Err(r.error("unknown external source location")),
        }
    }
    fn exact(&self, o: &Self) -> bool {
        self == o
    }
}

impl CborValue for IfccadExternalSourceContent {
    #[cfg(test)]
    fn registered_codes() -> &'static [(u64, &'static str)] {
        &[
            (0, "Dwg"),
            (1, "Dxf"),
            (2, "Ifccad"),
            (3, "Shx"),
            (4, "Font"),
            (5, "Ctb"),
            (6, "Stb"),
            (7, "DataFile"),
            (8, "Ifc"),
            (9, "Image"),
        ]
    }
    fn encode(&self, w: &mut CborWriter) -> Result<(), IfccadCborEncodeError> {
        if let Self::Ifc { project_global_id } = self {
            w.map(2)?;
            w.u64(0)?;
            w.u64(8)?;
            w.u64(1)?;
            w.map(1)?;
            w.u64(0)?;
            return project_global_id.encode(w);
        }
        let file_code = match self {
            Self::Shx {} => Some(3),
            Self::Font {} => Some(4),
            Self::Ctb { .. } => Some(5),
            Self::Stb { .. } => Some(6),
            Self::DataFile {} => Some(7),
            Self::Image {} => Some(9),
            _ => None,
        };
        if let Some(code) = file_code {
            w.map(2)?;
            w.u64(0)?;
            w.u64(code)?;
            w.u64(1)?;
            w.map(u64::from(self.sha256().is_some()))?;
            if let Some(sha) = self.sha256() {
                w.u64(0)?;
                sha.to_owned().encode(w)?;
            }
            return Ok(());
        }
        let (code, base_point, insertion_unit, fingerprint_guid) = match self {
            Self::Dwg {
                base_point,
                insertion_unit,
                fingerprint_guid,
            } => (0, base_point, insertion_unit, fingerprint_guid.as_ref()),
            Self::Dxf {
                base_point,
                insertion_unit,
                fingerprint_guid,
            } => (1, base_point, insertion_unit, fingerprint_guid.as_ref()),
            Self::Ifccad {
                base_point,
                insertion_unit,
            } => (2, base_point, insertion_unit, None),
            Self::Ifc { .. }
            | Self::Shx {}
            | Self::Font {}
            | Self::Ctb { .. }
            | Self::Stb { .. }
            | Self::DataFile {}
            | Self::Image {} => unreachable!("file resources encoded above"),
        };
        w.map(2)?;
        w.u64(0)?;
        w.u64(code)?;
        w.u64(1)?;
        w.map(1 + u64::from(insertion_unit.is_some()) + u64::from(fingerprint_guid.is_some()))?;
        w.u64(0)?;
        base_point.encode(w)?;
        if let Some(v) = insertion_unit {
            w.u64(1)?;
            v.encode(w)?;
        }
        if let Some(v) = fingerprint_guid {
            w.u64(2)?;
            v.encode(w)?;
        }
        Ok(())
    }
    fn decode(r: &mut CborReader<'_>) -> Result<Self, IfccadCborReadError> {
        let mut f = RecordFields::new(r, &[(0, "kind"), (1, "body")])?;
        let code: u64 = f.take(0, None)?;
        if code > 9 {
            return Err(r.error("unknown external source format"));
        }
        let body = f.span(1)?;
        f.finish()?;
        if code == 8 {
            let mut fields = RecordFields::new(&body, &[(0, "project_global_id")])?;
            let project_global_id = fields.take(0, None)?;
            fields.finish()?;
            return Ok(Self::Ifc { project_global_id });
        }
        if code >= 3 {
            let mut fields = RecordFields::new(
                &body,
                if matches!(code, 5 | 6) {
                    &[(0, "sha256")]
                } else {
                    &[]
                },
            )?;
            let sha256 = if matches!(code, 5 | 6) {
                fields.take(0, Some(None))?
            } else {
                None
            };
            fields.finish()?;
            return Ok(match code {
                3 => Self::Shx {},
                4 => Self::Font {},
                5 => Self::Ctb { sha256 },
                6 => Self::Stb { sha256 },
                7 => Self::DataFile {},
                9 => Self::Image {},
                _ => unreachable!(),
            });
        }
        let dwg_fields = &[
            (0, "base_point"),
            (1, "insertion_unit"),
            (2, "fingerprint_guid"),
        ];
        let fields = if code == 2 {
            &dwg_fields[..2]
        } else {
            &dwg_fields[..]
        };
        let mut b = RecordFields::new(&body, fields)?;
        let base_point = b.take(0, None)?;
        let insertion_unit = b.take(1, Some(None))?;
        let value = match code {
            0 => Self::Dwg {
                base_point,
                insertion_unit,
                fingerprint_guid: b.take(2, Some(None))?,
            },
            1 => Self::Dxf {
                base_point,
                insertion_unit,
                fingerprint_guid: b.take(2, Some(None))?,
            },
            2 => Self::Ifccad {
                base_point,
                insertion_unit,
            },
            _ => unreachable!(),
        };
        b.finish()?;
        Ok(value)
    }
    fn exact(&self, o: &Self) -> bool {
        if matches!(self, Self::Ifc { .. }) {
            return self == o;
        }
        self.format() == o.format()
            && self.base_point().exact(&o.base_point())
            && self.insertion_unit() == o.insertion_unit()
            && self.fingerprint_guid() == o.fingerprint_guid()
            && self.sha256() == o.sha256()
    }
}

unit_enum!(IfccadXrefReferenceType; 0 => Attach, 1 => Overlay);
