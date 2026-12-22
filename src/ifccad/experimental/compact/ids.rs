//! Both identity streams share a prefix dictionary. Only the physical
//! encoding uses small local numbers. Every counter remains explicit.
use super::{bad, Error, Uuid};
use std::collections::{BTreeMap, HashSet};

fn varint(out: &mut Vec<u8>, mut v: u64) {
    while v >= 128 {
        out.push(v as u8 | 128);
        v >>= 7;
    }
    out.push(v as u8);
}

fn take(input: &mut &[u8]) -> Result<u64, Error> {
    // Prefix indices are u32, zigzag counter differences need at most 33 bits.
    let mut value = 0;
    for shift in (0..35).step_by(7) {
        let Some((&b, rest)) = input.split_first() else {
            return Err(bad("truncated UUID stream"));
        };
        *input = rest;
        value |= u64::from(b & 127) << shift;
        if b < 128 {
            if b == 0 && shift != 0 {
                return Err(bad("non-minimal UUID integer"));
            }
            return Ok(value);
        }
    }
    Err(bad("oversized UUID integer"))
}

pub(super) fn pack(ids: &[Uuid]) -> (Vec<u8>, Vec<u8>) {
    let mut prefixes = Vec::new();
    let mut lookup = BTreeMap::new();
    for id in ids {
        let prefix = &id.as_bytes()[..12];
        lookup.entry(prefix).or_insert_with(|| {
            let i = prefixes.len() / 12;
            prefixes.extend_from_slice(prefix);
            i
        });
    }
    let mut previous = vec![0i64; lookup.len()];
    let mut out = Vec::new();
    for id in ids {
        let bytes = id.as_bytes();
        let k = lookup[&bytes[..12]];
        if lookup.len() > 1 {
            varint(&mut out, k as u64);
        }
        let counter = i64::from(u32::from_be_bytes(bytes[12..].try_into().unwrap()));
        let delta = counter - previous[k];
        previous[k] = counter;
        varint(&mut out, ((delta << 1) ^ (delta >> 63)) as u64);
    }
    (prefixes, out)
}

pub(super) fn unpack(prefixes: &[u8], mut stream: &[u8], count: usize) -> Result<Vec<Uuid>, Error> {
    let (prefixes, tail) = prefixes.as_chunks::<12>();
    let n = prefixes.len();
    if n == 0 || n > count || !tail.is_empty() || stream.len() < count {
        return Err(bad("invalid UUID directory"));
    }
    let mut seen = HashSet::new();
    if prefixes.iter().any(|p| !seen.insert(p)) {
        return Err(bad("duplicate prefix"));
    }
    let mut previous = vec![None; n];
    let mut ids = Vec::new();
    for _ in 0..count {
        let slot = if n == 1 {
            0
        } else {
            usize::try_from(take(&mut stream)?).map_err(|_| bad("prefix overflow"))?
        };
        let last = previous
            .get_mut(slot)
            .ok_or_else(|| bad("unknown prefix"))?;
        let z = take(&mut stream)?;
        let delta = (z >> 1) as i64 ^ -((z & 1) as i64);
        let counter = u32::try_from(i64::from(last.unwrap_or(0u32)) + delta)
            .map_err(|_| bad("UUID counter overflow"))?;
        *last = Some(counter);
        let mut bytes = [0; 16];
        bytes[..12].copy_from_slice(&prefixes[slot]);
        bytes[12..].copy_from_slice(&counter.to_be_bytes());
        ids.push(Uuid::from_bytes(bytes));
    }
    if !stream.is_empty() || previous.contains(&None) {
        return Err(bad("unused UUID data"));
    }
    Ok(ids)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn interleaved_prefixes_and_unsigned_boundaries() {
        let ids = [(1, u32::MAX), (2, 3), (1, 0), (2, 4), (1, 19)].map(|(prefix, n)| {
            let mut b = [prefix; 16];
            b[12..].copy_from_slice(&n.to_be_bytes());
            Uuid::from_bytes(b)
        });
        let (p, b) = pack(&ids);
        assert_eq!(unpack(&p, &b, ids.len()).unwrap(), ids);
        for i in 0..b.len() {
            assert!(unpack(&p, &b[..i], ids.len()).is_err());
        }
        assert!(unpack(&p, &[2, 0, 0, 0], 2).is_err());
        assert!(unpack(&p[..12], &[1], 1).is_err());
        assert!(unpack(&p[..12], &[128, 0], 1).is_err());
        assert!(unpack(&p[..12], &[255; 6], 1).is_err());
        let seq = (1..=4)
            .map(|i| Uuid::from_u128((1 << 100) + i))
            .collect::<Vec<_>>();
        let (p, b) = pack(&seq);
        assert_eq!(b, [2, 2, 2, 2]);
        assert_eq!(unpack(&p, &b, 4).unwrap(), seq);
    }
}
