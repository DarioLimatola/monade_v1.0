//! A visit owns one borrowed transpose. No lookup can supply a second
//! panel, and no transpose survives a switch or a cold replay.
use super::{cut, observe, vote, Checked, Index, Observations, Panel, Vote, ALL};
use crate::archive::relevance::panel::bound;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Layout {
    A,
    B,
    C,
    D,
}
use Layout::*;
const PATH: [Layout; 7] = [A, B, A, C, A, D, A];

impl Layout {
    fn build(self) -> Checked<Panel> {
        bound(if self == C { 0x101 } else { ALL }, self != D, self == B)
    }
}

#[derive(Clone, Copy)]
struct Query {
    support: u128,
    obs: Observations,
}

type ResultBits = (u128, Vote);

// Keep one fixed stack slot. Boxing only the indexed arm would measure
// heap allocation at every visit and change the space budget.
#[expect(
    clippy::large_enum_variant,
    reason = "bounded allocation-free comparison"
)]
enum Engine<'a> {
    Full(&'a Panel),
    Rows(Index<'a>),
}

impl<'a> Engine<'a> {
    fn new(panel: &'a Panel, rows: bool) -> Checked<Self> {
        if rows {
            Ok(Self::Rows(Index::for_panel(panel)?))
        } else {
            Ok(Self::Full(panel))
        }
    }

    fn answer(&self, query: Query) -> Checked<ResultBits> {
        let Query { obs, support } = query;
        let panel = match self {
            Self::Full(panel) => *panel,
            Self::Rows(index) => index.full,
        };
        if support & !panel.ids != 0 || obs.yes & !obs.seen != 0 {
            return Err("invalid support or noncanonical observation");
        }
        let ids = match self {
            Self::Full(_) if obs.seen == 0 => support,
            Self::Full(_) => obs.fit(&panel.columns, support),
            Self::Rows(index) => index.within(obs, support).ids,
        };
        Ok((ids, vote(&panel.columns, ids)))
    }
}

#[derive(Default, Debug, PartialEq, Eq)]
struct Counts {
    sizes: [u32; 3],
    survivors: u32,
    known: u32,
    yes: u32,
}

fn audit(panel: &Panel) -> Checked<Counts> {
    let full = Engine::new(panel, false)?;
    let rows = Engine::new(panel, true)?;
    let mut counts = Counts::default();
    for seed in 4096..4224 {
        let seen = cut(seed);
        let mut yes = seen;
        loop {
            let query = Query {
                support: panel.ids,
                obs: Observations { seen, yes },
            };
            let (ids, v) = full.answer(query)?;
            if rows.answer(query)? != (ids, v) {
                return Err("panel parity");
            }
            counts.sizes[ids.count_ones().min(2) as usize] += 1;
            counts.survivors += ids.count_ones();
            counts.known += v.known.count_ones();
            counts.yes += v.yes.count_ones();
            if yes == 0 {
                break;
            }
            yes = (yes - 1) & seen;
        }
    }
    Ok(counts)
}

pub(crate) fn run(cost: bool) -> Checked<()> {
    if cost {
        return timing::measure();
    }
    println!("visit,layout,units,ids,empty,single,multi,survivors,known,yes");
    let original = A.build()?;
    for (visit, layout) in PATH.into_iter().enumerate() {
        let panel = layout.build()?;
        if matches!(layout, A | D) && panel.columns != original.columns {
            return Err("changed semantics on replay or unsharing");
        }
        if layout == B && panel.columns == original.columns {
            return Err("ineffective binding swap");
        }
        let Counts {
            sizes: [empty, one, many],
            survivors,
            known,
            yes,
        } = audit(&panel)?;
        println!(
            "{visit},{layout:?},{},{},{empty},{one},{many},{survivors},{known},{yes}",
            panel.units,
            panel.ids.count_ones()
        );
    }
    Ok(())
}

#[path = "switching/marginal.rs"]
pub(crate) mod marginal;
#[cfg(test)]
#[path = "switching/tests.rs"]
mod tests;
#[path = "switching/timing.rs"]
mod timing;
