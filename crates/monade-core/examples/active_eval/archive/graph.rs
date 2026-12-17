//! Rebuild actual units from logical roles. No physical UnitId survives a build.
use super::super::fork::{append, ternary, OPS};
use super::Checked;
use monade_core::ticks::{Context, Lanes, Network, Source, UnitId};

pub(super) const ALL: u16 = 0x1ff;
pub(super) const ORIGINAL: [u8; 4] = [0, 1, 2, 3];
pub(super) const MOVED: [u8; 4] = [7, 5, 4, 6];
pub(super) type Columns = [u16; 27];

#[derive(Debug, Clone, Copy)]
pub(super) enum Mode {
    Expanded,
    Syntax,
    Archive(u16),
}

fn op(code: usize, a: bool, b: bool) -> bool {
    match code {
        0 => a && b,
        1 => a || b,
        2 => a ^ b,
        _ => unreachable!(),
    }
}

fn prefix(p: usize, r: u8) -> bool {
    op(p % 3, op(p / 3, r & 1 != 0, r & 2 != 0), r & 4 != 0)
}

// Source and scoring oracle only. Candidate columns come from Network.
pub(super) fn truth(id: usize) -> u16 {
    (0..16).fold(0, |t, r| {
        t | (u16::from(op(id % 3, prefix(id / 3, r), r & 8 != 0)) << r)
    })
}

pub(super) fn read(net: &Network, id: UnitId) -> Checked<Option<bool>> {
    let (b, k) = net.output(id).ok_or("missing archive exit")?.parts();
    Ok((k & 1 != 0).then_some(b & 1 != 0))
}

pub(super) struct Audit {
    pub columns: Columns,
    pub units: usize,
}

pub(super) fn audit(request: u16, mode: Mode, layout: [u8; 4]) -> Checked<Audit> {
    use Source::{Current, Input};
    if request == 0
        || request & !ALL != 0
        || layout
            .iter()
            .enumerate()
            .any(|(i, x)| *x >= 8 || layout[..i].contains(x))
    {
        return Err("invalid prefixes or bindings");
    }
    let [a, b, c, d] = layout.map(Input);
    let mut nodes = Vec::with_capacity(81);
    let mut outputs = Vec::with_capacity(27);
    let mut first = [None; 3];
    for p in 0..9 {
        if request >> p & 1 == 0 {
            continue;
        }
        let share = match mode {
            Mode::Expanded => false,
            Mode::Syntax => true,
            Mode::Archive(mask) => mask >> p & 1 != 0,
        };
        let mut cached = None;
        for (k, gate) in OPS.into_iter().enumerate() {
            let exit = if let Some(y) = cached {
                y
            } else {
                let mut build = || append(&mut nodes, OPS[p / 3], a, b);
                let x = if matches!(mode, Mode::Syntax) {
                    *first[p / 3].get_or_insert_with(build)
                } else {
                    build()
                };
                let y = append(&mut nodes, OPS[p % 3], Current(x, 0), c);
                if share {
                    cached = Some(y)
                }
                y
            };
            let out = append(&mut nodes, gate, Current(exit, 0), d);
            outputs.push((3 * p + k, exit, out));
        }
    }
    let units = nodes.len();
    let mut ctx = Context {
        world: 0xa9,
        episode: 0,
    };
    let mut net = Network::new(&nodes, units, ctx)?;
    let remap = |v: u8| {
        layout
            .iter()
            .enumerate()
            .fold(0, |m, (i, l)| m | ((v >> i & 1) << l))
    };
    let mut columns = [0; 27];
    for i in 0..81 {
        let (r, known) = ternary(i, 4);
        ctx.episode = i as u64;
        net.reset(ctx);
        net.advance(ctx, Lanes::new(remap(r), remap(known)), units)?;
        for &(id, exit, out) in &outputs {
            let x = prefix(id / 3, r);
            let vote = read(&net, out)?;
            // Probe the internal exit even when d hides every consumer.
            if read(&net, exit)? != (known & 7 == 7).then_some(x)
                || vote != (known == 15).then_some(op(id % 3, x, r & 8 != 0))
            {
                return Err("archive masked mismatch");
            }
            if vote == Some(true) {
                columns[id] |= 1 << r
            }
        }
    }
    Ok(Audit { columns, units })
}
