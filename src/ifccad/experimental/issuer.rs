use super::Error;
use std::collections::HashSet;
use uuid::Uuid;

// The caller creates a new issuer for each save. Only identities survive a save.
pub(super) struct Issuer {
    used: HashSet<[u8; 12]>,
    current: [u8; 16],
    counter: u32,
}

impl Issuer {
    pub(super) fn new(existing: impl Iterator<Item = Uuid>) -> Self {
        Self {
            used: existing
                .map(|id| id.as_bytes()[..12].try_into().unwrap())
                .collect(),
            current: [0; 16],
            counter: u32::MAX,
        }
    }

    pub(super) fn issue(&mut self) -> Result<Uuid, Error> {
        self.issue_with(getrandom::fill)
    }

    fn issue_with(
        &mut self,
        mut fill: impl FnMut(&mut [u8]) -> Result<(), getrandom::Error>,
    ) -> Result<Uuid, Error> {
        if self.counter == u32::MAX {
            for _ in 0..16 {
                fill(&mut self.current[..12]).map_err(|e| Error::Entropy(e.to_string()))?;
                let prefix: [u8; 12] = Uuid::new_v8(self.current).as_bytes()[..12]
                    .try_into()
                    .unwrap();
                if self.used.insert(prefix) {
                    self.counter = 0;
                    break;
                }
            }
        }
        self.counter = self
            .counter
            .checked_add(1)
            .ok_or_else(|| Error::Entropy("no unused UUID prefix".into()))?;
        self.current[12..].copy_from_slice(&self.counter.to_be_bytes());
        Ok(Uuid::new_v8(self.current))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rollover_and_collision_are_checked_after_masking() {
        let mut writer = Issuer::new(std::iter::empty());
        let first = writer
            .issue_with(|p| {
                p.fill(0);
                Ok(())
            })
            .unwrap();
        assert_eq!(first.to_string(), "00000000-0000-8000-8000-000000000001");
        writer.counter = u32::MAX - 1;
        assert_eq!(
            writer.issue().unwrap().as_u128() - first.as_u128(),
            u128::from(u32::MAX) - 1
        );
        let mut tries = 0;
        let next = writer
            .issue_with(|p| {
                tries += 1;
                p[6] = 0xf0;
                p[8] = 0xc0;
                p[0] = tries - 1;
                Ok(())
            })
            .unwrap();
        assert_eq!(tries, 2);
        assert_eq!(next.to_string(), "01000000-0000-8000-8000-000000000001");
        let mut other = Issuer::new([first].into_iter());
        assert!(other
            .issue_with(|p| {
                p.fill(0);
                Ok(())
            })
            .is_err());
    }
}
