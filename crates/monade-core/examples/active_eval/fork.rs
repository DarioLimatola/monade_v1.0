//! All 81 programs share the subexpressions of l(h(g(a,b),c),k(d,e)).
//! Input rows are a + 2c + 4d + 8e + 16b. Only lane zero is observed.
use super::{Checked, ALL};
use monade_core::{
    atom::{input_gates, Atom, Logic},
    ticks::{Context, Lanes, Network, Source, Unit, UnitId},
};

const OPS: [Logic; 3] = [Logic::And, Logic::Or, Logic::Xor];
const WIDTH: usize = 3 + 9 + 3 + 81;

fn append(nodes: &mut Vec<Unit>, op: Logic, a: Source, b: Source) -> UnitId {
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

impl Table {
    pub fn build() -> Checked<Self> {
        use Source::{Current, Input};
        let mut nodes = Vec::with_capacity(WIDTH);
        let first = OPS.map(|g| append(&mut nodes, g, Input(0), Input(4)));
        let left = first.map(|x| OPS.map(|h| append(&mut nodes, h, Current(x, 0), Input(1))));
        let right = OPS.map(|k| append(&mut nodes, k, Input(2), Input(3)));
        let mut exits = Vec::with_capacity(81);
        for x in left.into_iter().flatten() {
            for y in right {
                for op in OPS {
                    exits.push(append(&mut nodes, op, Current(x, 0), Current(y, 0)));
                }
            }
        }
        let mut ctx = Context {
            world: 0x5039,
            episode: 0,
        };
        let mut net = Network::new(&nodes, WIDTH, ctx)?;
        let mut yes = [0; 32];
        for (r, mask) in yes.iter_mut().enumerate() {
            ctx.episode = r as u64;
            net.reset(ctx);
            net.advance(ctx, Lanes::new(r as u8, 31), WIDTH)?;
            for (i, &id) in exits.iter().enumerate() {
                let (value, known) = net.output(id).ok_or("missing output")?.parts();
                if known & 1 == 0 {
                    return Err("unknown prediction");
                }
                *mask |= u128::from(value & 1) << i;
            }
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
