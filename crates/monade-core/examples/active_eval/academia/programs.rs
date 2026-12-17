//! Compose two ordered three-input primitives and a binary outer gate.
//! The judge is scalar. Only verified Tensor8 outputs populate the tables.
use crate::fork::{append, ternary, OPS};
use monade_core::ticks::{Context, Lanes, Network, Source, UnitId};

pub(super) struct Programs {
    pub primitives: [u8; 9],
    pub columns: [u64; 243],
    /// Sum over all three shards, including repeated right-hand nodes.
    pub units: usize,
}

fn gate(op: usize, a: bool, b: bool) -> bool {
    match op {
        0 => a && b,
        1 => a || b,
        2 => a ^ b,
        _ => unreachable!(),
    }
}

pub(super) fn primitive(id: usize, row: u8) -> bool {
    let first = gate(id / 3, row & 1 != 0, row & 2 != 0);
    gate(id % 3, first, row & 4 != 0)
}

pub(super) fn truth(id: usize, row: u8) -> bool {
    let left = primitive(id / 27, row);
    let right = primitive(id / 3 % 9, row >> 3);
    gate(id % 3, left, right)
}

fn checked(net: &Network, id: UnitId, expected: Option<bool>) -> Result<bool, &'static str> {
    let (bits, known) = net.output(id).ok_or("missing composition unit")?.parts();
    let bit = bits & 1 != 0;
    if (known & 1 != 0).then_some(bit) != expected {
        return Err("masked composition mismatch");
    }
    Ok(bit)
}

// A monolithic graph would take 267 units, exceeding Network::LIMIT.
// Fix the first left gate per shard and share all common subexpressions.
fn shard(first: usize, out: &mut Programs) -> Result<(), &'static str> {
    use Source::{Current, Input};
    const UNITS: usize = 1 + 3 + 3 + 9 + 81;
    let mut nodes = Vec::with_capacity(UNITS);
    let root = append(&mut nodes, OPS[first], Input(0), Input(1));
    let left = OPS.map(|op| append(&mut nodes, op, Current(root, 0), Input(2)));
    let roots = OPS.map(|op| append(&mut nodes, op, Input(3), Input(4)));
    let right = roots.map(|r| OPS.map(|op| append(&mut nodes, op, Current(r, 0), Input(5))));
    let mut exits = Vec::with_capacity(81);
    for a in left {
        for b in right.iter().flatten() {
            for op in OPS {
                exits.push(append(&mut nodes, op, Current(a, 0), Current(*b, 0)));
            }
        }
    }

    let mut ctx = Context {
        world: 0xacad,
        episode: 0,
    };
    let mut net = Network::new(&nodes, UNITS, ctx)?;
    out.units += nodes.len();
    for i in 0..729 {
        let (row, known) = ternary(i, 6);
        ctx.episode = i as u64;
        net.reset(ctx);
        net.advance(ctx, Lanes::new(row, known), UNITS)?;
        let expected = |mask, value| (known & mask == mask).then_some(value);
        checked(
            &net,
            root,
            expected(3, gate(first, row & 1 != 0, row & 2 != 0)),
        )?;
        for (h, id) in left.iter().enumerate() {
            let p = first * 3 + h;
            if checked(&net, *id, expected(7, primitive(p, row)))? {
                out.primitives[p] |= 1 << (row & 7);
            }
        }
        for (g, id) in roots.iter().enumerate() {
            checked(
                &net,
                *id,
                expected(24, gate(g, row & 8 != 0, row & 16 != 0)),
            )?;
        }
        for (p, id) in right.iter().flatten().enumerate() {
            checked(&net, *id, expected(56, primitive(p, row >> 3)))?;
        }
        for (offset, id) in exits.iter().enumerate() {
            let p = first * 81 + offset;
            if checked(&net, *id, expected(63, truth(p, row)))? {
                out.columns[p] |= 1 << row;
            }
        }
    }
    Ok(())
}

pub(super) fn build() -> Result<Programs, &'static str> {
    let mut out = Programs {
        primitives: [0; 9],
        columns: [0; 243],
        units: 0,
    };
    for first in 0..3 {
        shard(first, &mut out)?;
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ordered_programs_preserve_all_logical_ids() {
        let t = build().unwrap();
        assert_eq!(t.units, 291);
        assert_eq!(t.primitives, [128, 248, 120, 224, 254, 30, 96, 246, 150]);
        assert_eq!(t.columns[0], 1 << 63);
        assert_eq!(t.columns[242], 0x6996_9669_9669_6996);
        assert_eq!(t.columns[1], 0xff80_8080_8080_8080);
        assert_eq!(t.columns[27], 0xf800_0000_0000_0000);
        for (id, column) in t.columns.iter().enumerate() {
            assert!(!t.columns[..id].contains(column));
        }
    }
}
