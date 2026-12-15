//! All 81 programs share the subexpressions of l(h(g(a,b),c),k(d,e)).
//! Input rows are a + 2c + 4d + 8e + 16b. Only lane zero is observed.
use super::{Checked, ALL};
use monade_core::{
    atom::{input_gates, Atom, Logic},
    ticks::{Context, Lanes, Network, Source, Unit, UnitId},
};

pub(super) const OPS: [Logic; 3] = [Logic::And, Logic::Or, Logic::Xor];
const WIDTH: usize = 3 + 9 + 3 + 81;

pub(super) fn append(nodes: &mut Vec<Unit>, op: Logic, a: Source, b: Source) -> UnitId {
    let id = UnitId(nodes.len() as u32);
    let mut inputs = [Source::Empty; 8];
    inputs[..2].copy_from_slice(&[a, b]);
    let mut gates = input_gates();
    gates.0[0] = Atom::new(op, 1).expect("lane one");
    nodes.push(Unit { id, gates, inputs });
    id
}

pub(super) struct Table {
    pub yes: [u128; 32],
}

// A physical node can supply many logical votes. The key is the
// requested ID mask and whether b is constrained to known false.
pub(super) struct Fork {
    net: Network,
    exits: Vec<(usize, UnitId)>,
    pub ids: u128,
    pub folded: bool,
    pub size: usize,
}

#[derive(Clone, Copy)]
pub(super) struct Fold([usize; 9]);

impl Fold {
    // Evaluate every candidate left exit on all nine ternary (a,c)
    // inputs. The equivalence is invalid for any other b.
    pub fn learn() -> Checked<Self> {
        use Source::{Current, Input};
        let mut nodes = Vec::new();
        let mut exits = Vec::new();
        for g in OPS {
            for h in OPS {
                let x = append(&mut nodes, g, Input(0), Input(4));
                exits.push(append(&mut nodes, h, Current(x, 0), Input(1)));
            }
        }
        let mut ctx = Context {
            world: 0x5039,
            episode: 0,
        };
        let mut net = Network::new(&nodes, 18, ctx)?;
        let mut signatures = [[None; 9]; 9];
        for i in 0..9 {
            let (bits, known) = ternary(i, 2);
            ctx.episode = i as u64;
            net.reset(ctx);
            net.advance(ctx, Lanes::new(bits, known | 16), 18)?;
            for (s, &id) in signatures.iter_mut().zip(&exits) {
                let (v, k) = net.output(id).ok_or("missing prefix")?.parts();
                s[i] = (k & 1 != 0).then_some(v & 1 != 0);
            }
        }
        let mut reps = [0; 9];
        for (i, s) in signatures.iter().enumerate() {
            reps[i] = signatures
                .iter()
                .position(|v| v == s)
                .ok_or("missing representative")?;
        }
        Ok(Self(reps))
    }

    pub fn checked() -> Checked<Self> {
        let fold = Self::learn()?;
        let mut full = Fork::build(ALL, None)?;
        let mut compact = Fork::build(ALL, Some(fold))?;
        for i in 0..243 {
            let (bits, known) = ternary(i, 5);
            let votes = full.step(bits, known)?;
            let expected = if known != 31 {
                (0, 0)
            } else {
                let yes = (0..81).fold(0u128, |m, id| {
                    m | (u128::from(oracle(id, bits as usize)) << id)
                });
                (ALL, yes)
            };
            if votes != expected {
                return Err("masked oracle mismatch");
            }
            if known & 16 != 0 && bits & 16 == 0 && compact.step(bits, known)? != votes {
                return Err("masked folding mismatch");
            }
        }
        Ok(fold)
    }
}

pub(super) fn ternary(mut i: usize, width: u8) -> (u8, u8) {
    let (mut value, mut known) = (0, 0);
    for j in 0..width {
        let trit = i % 3;
        if trit != 2 {
            known |= 1 << j;
        }
        if trit == 1 {
            value |= 1 << j;
        }
        i /= 3;
    }
    (value, known)
}

impl Fork {
    pub fn build(ids: u128, fold: Option<Fold>) -> Checked<Self> {
        use Source::{Current, Input};
        if ids == 0 || ids & !ALL != 0 {
            return Err("invalid logical mask");
        }
        let mut nodes = Vec::with_capacity(WIDTH);
        let mut exits = Vec::with_capacity(ids.count_ones() as usize);
        let mut first = [None; 3];
        let mut left = [None; 9];
        let mut right = [None; 3];
        let mut last = [None; 81];
        for id in 0..81 {
            if ids >> id & 1 == 0 {
                continue;
            }
            let p = fold.map_or(id / 9, |f| f.0[id / 9]);
            let (g, h, k, l) = (p / 3, p % 3, id / 3 % 3, id % 3);
            let x = *first[g].get_or_insert_with(|| append(&mut nodes, OPS[g], Input(0), Input(4)));
            let y =
                *left[p].get_or_insert_with(|| append(&mut nodes, OPS[h], Current(x, 0), Input(1)));
            let z = *right[k].get_or_insert_with(|| append(&mut nodes, OPS[k], Input(2), Input(3)));
            let out = *last[9 * p + id % 9]
                .get_or_insert_with(|| append(&mut nodes, OPS[l], Current(y, 0), Current(z, 0)));
            exits.push((id, out));
        }
        let ctx = Context {
            world: 0x5039,
            episode: 0,
        };
        let net = Network::new(&nodes, WIDTH, ctx)?;
        Ok(Self {
            net,
            exits,
            ids,
            folded: fold.is_some(),
            size: nodes.len(),
        })
    }

    pub fn step(&mut self, bits: u8, known: u8) -> Checked<(u128, u128)> {
        if self.folded && (known & 16 == 0 || bits & 16 != 0) {
            return Err("invalid fold context");
        }
        let ctx = Context {
            world: 0x5039,
            episode: u64::from(bits) | (u64::from(known) << 8),
        };
        self.net.reset(ctx);
        self.net.advance(ctx, Lanes::new(bits, known), self.size)?;
        let (mut valid, mut yes) = (0, 0);
        for &(i, id) in &self.exits {
            let (v, k) = self.net.output(id).ok_or("missing output")?.parts();
            valid |= u128::from(k & 1) << i;
            yes |= u128::from(v & 1) << i;
        }
        Ok((valid, yes))
    }
}

impl Table {
    pub fn build() -> Checked<Self> {
        let mut graph = Fork::build(ALL, None)?;
        let mut yes = [0; 32];
        for (i, mask) in yes.iter_mut().enumerate() {
            let (valid, v) = graph.step(i as u8, 31)?;
            if valid != ALL {
                return Err("unknown prediction");
            }
            *mask = v;
        }
        Ok(Self { yes })
    }

    // Derive the fixed comparator entirely from network predictions. A row
    // must hit each pair's XOR support. Disjoint witnesses certify the bound.
    pub fn fixed(&self) -> Checked<u32> {
        let mut columns = [0u32; 81];
        for (i, col) in columns.iter_mut().enumerate() {
            for (r, &yes) in self.yes.iter().enumerate() {
                *col |= (((yes >> i) & 1) as u32) << r;
            }
        }
        let mut minimal = Vec::<u32>::new();
        for (i, &x) in columns.iter().enumerate() {
            for &y in &columns[..i] {
                let support = x ^ y;
                if support == 0 {
                    return Err("duplicate programs");
                }
                if minimal.iter().any(|&s| s & !support == 0) {
                    continue;
                }
                minimal.retain(|&s| s & support != support);
                minimal.push(support);
            }
        }
        let (mut seen, mut fixed) = (0, 0u32);
        for s in minimal {
            if s & seen != 0 {
                return Err("overlapping supports");
            }
            fixed |= 1 << s.trailing_zeros();
            seen |= s;
        }
        for (i, &x) in columns.iter().enumerate() {
            if columns[..i].iter().any(|&y| (x ^ y) & fixed == 0) {
                return Err("incomplete design");
            }
        }
        Ok(fixed)
    }

    pub fn validate(&self) -> Checked<()> {
        for (r, &yes) in self.yes.iter().enumerate() {
            if yes & !ALL != 0 || (0..81).any(|i| (yes >> i & 1 != 0) != oracle(i, r)) {
                return Err("network differs from specification");
            }
        }
        Ok(())
    }
}

// Direct truth specification for the synthetic speaker and offline audit.
// Never called by the selector.
pub(super) fn oracle(i: usize, r: usize) -> bool {
    fn apply(op: usize, x: bool, y: bool) -> bool {
        match op % 3 {
            0 => x && y,
            1 => x || y,
            _ => x != y,
        }
    }
    let [a, c, d, e, b] = [1, 2, 4, 8, 16].map(|m| r & m != 0);
    apply(i, apply(i / 9, apply(i / 27, a, b), c), apply(i / 3, d, e))
}
