//! Per-skill evidence. Each row with a strict majority casts one vote,
//! regardless of how often the curriculum presented it.

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub(super) struct Model {
    seen: [u32; 8],
    yes: [u32; 8],
    // Newest label in bit zero. Only min(seen, 3) bits are meaningful.
    recent: [u8; 8],
}

fn majority(yes: u32, seen: u32) -> Option<bool> {
    let no = seen - yes;
    (yes != no).then_some(yes > no)
}

impl Model {
    pub(super) fn observe(&mut self, row: u8, value: bool) -> Result<(), &'static str> {
        let i = usize::from(row);
        if i >= self.seen.len() {
            return Err("invalid skill row");
        }
        // All counters and their sums are bounded by the episode limit.
        if self.seen.iter().sum::<u32>() >= 1_000_000 {
            return Err("skill episode limit");
        }
        self.seen[i] += 1;
        self.yes[i] += u32::from(value);
        self.recent[i] = (self.recent[i] << 1 | u8::from(value)) & 7;
        Ok(())
    }

    pub(super) fn fits(&self, programs: &[u8; 9], recent: bool) -> u16 {
        let (mut known, mut values) = (0u8, 0u8);
        for i in 0..8 {
            let label = if recent {
                majority(self.recent[i].count_ones(), self.seen[i].min(3))
            } else {
                majority(self.yes[i], self.seen[i])
            };
            if let Some(value) = label {
                known |= 1 << i;
                values |= u8::from(value) << i;
            }
        }
        let losses = programs.map(|p| ((p ^ values) & known).count_ones());
        let best = losses.iter().copied().min().expect("nine programs");
        losses
            .iter()
            .enumerate()
            .fold(0, |ids, (i, &loss)| ids | (u16::from(loss == best) << i))
    }

    pub(super) fn global(&self) -> Option<bool> {
        majority(self.yes.iter().sum(), self.seen.iter().sum())
    }

    pub(super) fn encode(&self, out: &mut Vec<u8>) {
        for i in 0..8 {
            out.extend(self.seen[i].to_le_bytes());
            out.extend(self.yes[i].to_le_bytes());
            out.push(self.recent[i]);
        }
    }
}

impl Model {
    pub(super) fn decode(input: &[u8]) -> Result<Self, &'static str> {
        if input.len() != 72 {
            return Err("wrong skill size");
        }
        let mut m = Self::default();
        for (i, b) in input.chunks_exact(9).enumerate() {
            let count = u32::from_le_bytes(b[0..4].try_into().unwrap());
            let yes = u32::from_le_bytes(b[4..8].try_into().unwrap());
            let len = count.min(3);
            let ones = b[8].count_ones();
            if b[8] >> len != 0 || yes > count || yes < ones || count - yes < len - ones {
                return Err("inconsistent evidence");
            }
            m.seen[i] = count;
            m.yes[i] = yes;
            m.recent[i] = b[8];
        }
        if m.total() > 1_000_000 {
            return Err("excessive skill count");
        }
        Ok(m)
    }
    pub(super) fn total(&self) -> u64 {
        self.seen.iter().map(|&n| u64::from(n)).sum()
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    // h(g(a,b),c) with g and h in AND, OR, XOR order.
    const PROGRAMS: [u8; 9] = [0x80, 0xf8, 0x78, 0xe0, 0xfe, 0x1e, 0x60, 0xf6, 0x96];

    #[test]
    fn outlier_then_persistent_shift_and_return() {
        let mut model = Model::default();
        for _ in 0..5 {
            for row in [1, 3, 5, 7] {
                model.observe(row, row == 7).unwrap();
            }
        }
        // Changing only row 1 moves the exact odd-row fit from 0 to 8.
        model.observe(1, true).unwrap();
        assert_eq!(model.fits(&PROGRAMS, true), 1);
        model.observe(1, true).unwrap();
        assert_eq!(model.fits(&PROGRAMS, true), 1 << 8);
        assert_eq!(model.fits(&PROGRAMS, false), 1);
        for _ in 0..2 {
            model.observe(1, false).unwrap();
        }
        assert_eq!(model.fits(&PROGRAMS, true), 1);
    }

    #[test]
    fn ties_unknowns_and_inconsistent_rows_keep_every_minimum() {
        let mut model = Model::default();
        assert_eq!(model.global(), None);
        model.observe(7, true).unwrap();
        assert_eq!(model.global(), Some(true));
        model.observe(7, false).unwrap();
        assert_eq!(model.global(), None);
        for recent in [false, true] {
            assert_eq!(model.fits(&PROGRAMS, recent), 0x1ff);
        }
        // Row 0 is false for every program. A contradiction adds the
        // same loss to all IDs and must not break or erase a tie.
        model.observe(0, true).unwrap();
        model.observe(1, false).unwrap();
        for recent in [false, true] {
            assert_eq!(model.fits(&PROGRAMS, recent), 0b001_001_111);
        }
    }

    #[test]
    fn rejected_updates_are_atomic_and_recent_order_is_encoded() {
        let mut model = Model::default();
        assert!(model.observe(8, false).is_err());
        assert_eq!(model, Model::default());
        for y in [true, false, false] {
            model.observe(0, y).unwrap();
        }
        let mut bytes = Vec::new();
        model.encode(&mut bytes);
        assert_eq!(bytes.len(), 72);
        assert_eq!(bytes[..9], [3, 0, 0, 0, 1, 0, 0, 0, 4]);
        model.seen[7] = 999_996;
        model.observe(0, false).unwrap();
        let before = model;
        assert!(model.observe(6, true).is_err());
        assert_eq!(model, before);
    }
}
