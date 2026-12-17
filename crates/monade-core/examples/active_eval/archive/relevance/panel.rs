//! Five-role graph. Derive new physical IDs for each layout and retain
//! logical IDs even when several programs agree on the observed rows.
use super::{group, Checked, Columns};
use crate::archive::graph::{read, ALL};
use crate::fork::{append, ternary, OPS};
use monade_core::ticks::{Context, Lanes, Network, Source};

pub(super) struct Panel {
    pub ids: u128,
    pub prefix_bits: [u8; 9],
    pub columns: Columns,
    pub units: usize,
}

pub(super) fn build(mask: u16, syntax: bool) -> Checked<Panel> {
    bound(mask, syntax, false)
}

// The writer always encodes the original roles. Only the graph's readers
// change, so the same external row may now produce a different label.
pub(super) fn bound(mask: u16, syntax: bool, swap_bc: bool) -> Checked<Panel> {
    use Source::{Current, Input};
    if mask == 0 || mask & !ALL != 0 {
        return Err("invalid support");
    }
    let mut ids = 0;
    let mut nodes = Vec::with_capacity(126);
    let mut outputs = Vec::with_capacity(81);
    let mut first = [None; 3];
    let layout = [7u8, 5, 4, 6, 2];
    let [a, b, c, d, e] = layout.map(Input);
    let (b, c, bit_b, bit_c) = if swap_bc { (c, b, 4, 2) } else { (b, c, 2, 4) };
    for p in 0..9 {
        if mask >> p & 1 == 0 {
            continue;
        }
        ids |= group(p);
        let mut start = || append(&mut nodes, OPS[p / 3], a, b);
        let g = if syntax {
            *first[p / 3].get_or_insert_with(start)
        } else {
            start()
        };
        let h = append(&mut nodes, OPS[p % 3], Current(g, 0), c);
        for (k, inner) in OPS.into_iter().enumerate() {
            let x = append(&mut nodes, inner, Current(h, 0), d);
            for (l, outer) in OPS.into_iter().enumerate() {
                let y = append(&mut nodes, outer, Current(x, 0), e);
                outputs.push((9 * p + 3 * k + l, h, x, y));
            }
        }
    }
    let units = nodes.len();
    let mut ctx = Context {
        world: 0xa95,
        episode: 0,
    };
    let mut net = Network::new(&nodes, units, ctx)?;
    let mut prefix_bits = [0; 9];
    let mut columns = [0; 81];
    let map = |v: u8| {
        layout
            .iter()
            .enumerate()
            .fold(0, |m, (i, l)| m | ((v >> i & 1) << l))
    };
    for i in 0..243 {
        let (r, known) = ternary(i, 5);
        ctx.episode = i as u64;
        net.reset(ctx);
        net.advance(ctx, Lanes::new(map(r), map(known)), units)?;
        for &(id, h, x, y) in &outputs {
            let vote = read(&net, y)?;
            let p = id / 9;
            let prefix =
                OPS[p % 3].apply(OPS[p / 3].apply(r & 1 != 0, r & bit_b != 0), r & bit_c != 0);
            let inner = OPS[id / 3 % 3].apply(prefix, r & 8 != 0);
            let outer = OPS[id % 3].apply(inner, r & 16 != 0);
            let exit = read(&net, h)?;
            if exit != (known & 7 == 7).then_some(prefix)
                || read(&net, x)? != (known & 15 == 15).then_some(inner)
                || vote != (known == 31).then_some(outer)
            {
                return Err("relevance masked exit");
            }
            if exit == Some(true) {
                prefix_bits[p] |= 1 << (r & 7)
            }
            if vote == Some(true) {
                columns[id] |= 1 << r
            }
        }
    }
    Ok(Panel {
        ids,
        prefix_bits,
        columns,
        units,
    })
}
