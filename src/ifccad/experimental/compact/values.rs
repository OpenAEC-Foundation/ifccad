//! CBOR tables carry the JSON value model. A four-byte CBOR byte string
//! interns an exact node UUID string. Literal text roundtrips identically.
use super::{bad, Error, Writer};
use minicbor::{data::Type, Decoder};
use serde_json::{Map, Value};
use std::collections::BTreeMap;

pub(super) fn write(e: &mut Writer, v: &Value, nodes: &BTreeMap<&str, u32>) -> Result<(), Error> {
    match v {
        Value::Null => {
            e.null()?;
        }
        Value::Bool(b) => {
            e.bool(*b)?;
        }
        Value::Number(n) => {
            if let Some(i) = n.as_u64() {
                e.u64(i)?;
            } else if let Some(i) = n.as_i64() {
                e.i64(i)?;
            } else {
                e.f64(n.as_f64().ok_or_else(|| bad("invalid float"))?)?;
            }
        }
        Value::String(s) => {
            if let Some(i) = nodes.get(s.as_str()) {
                e.bytes(&i.to_be_bytes())?;
            } else {
                e.str(s)?;
            }
        }
        Value::Array(a) => {
            e.array(a.len() as u64)?;
            for x in a {
                write(e, x, nodes)?;
            }
        }
        Value::Object(m) => {
            e.map(m.len() as u64)?;
            for (k, x) in m {
                e.str(k)?;
                write(e, x, nodes)?;
            }
        }
    }
    Ok(())
}

pub(super) fn read(d: &mut Decoder<'_>, paths: &[String], depth: usize) -> Result<Value, Error> {
    if depth > 96 {
        return Err(bad("component nested too deeply"));
    }
    Ok(match d.datatype()? {
        Type::Null => {
            d.null()?;
            Value::Null
        }
        Type::Bool => Value::Bool(d.bool()?),
        Type::U8 | Type::U16 | Type::U32 | Type::U64 => Value::from(d.u64()?),
        Type::I8 | Type::I16 | Type::I32 | Type::I64 => Value::from(d.i64()?),
        Type::F64 => Value::Number(
            serde_json::Number::from_f64(d.f64()?).ok_or_else(|| bad("nonfinite float"))?,
        ),
        Type::String => Value::from(d.str()?),
        Type::Bytes => {
            let i = u32::from_be_bytes(
                d.bytes()?
                    .try_into()
                    .map_err(|_| bad("bad UUID reference"))?,
            );
            Value::String(
                paths
                    .get(i as usize)
                    .ok_or_else(|| bad("unknown node reference"))?
                    .clone(),
            )
        }
        Type::Array => {
            let mut a = Vec::new();
            for _ in 0..d.array()?.ok_or_else(|| bad("indefinite array"))? {
                a.push(read(d, paths, depth + 1)?);
            }
            Value::Array(a)
        }
        Type::Map => {
            let mut m = Map::new();
            for _ in 0..d.map()?.ok_or_else(|| bad("indefinite map"))? {
                let key = d.str()?.to_owned();
                if m.insert(key, read(d, paths, depth + 1)?).is_some() {
                    return Err(bad("duplicate component field"));
                }
            }
            Value::Object(m)
        }
        _ => return Err(bad("unsupported table value")),
    })
}
