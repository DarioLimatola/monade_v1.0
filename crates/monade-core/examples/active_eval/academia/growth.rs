//! Candidate macros are mined from the query transcripts of distinct,
//! uniquely identified tasks. The execution baseline shares syntax too.
use super::{
    compose::{Evidence, TRAIN},
    programs::{truth, Programs},
    Checked,
};
use crate::fork::{append, ternary, OPS};
use monade_core::ticks::{Context, Lanes, Network, Source, Unit, UnitId};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Layout {
    Expanded,
    Proposed,
    Syntax,
}

#[derive(Default)]
struct Plan {
    roots: [[Option<UnitId>; 3]; 2],
    macros: [[Option<UnitId>; 9]; 2],
    nodes: Vec<Unit>,
}

impl Plan {
    fn insert(&mut self, side: usize, p: usize, layout: Layout, count: u8) -> UnitId {
        use Source::{Current, Input};
        let share = layout == Layout::Syntax || (layout == Layout::Proposed && count >= 2);
        if share {
            if let Some(id) = self.macros[side][p] {
                return id;
            }
        }
        let offset = 3 * side as u8;
        let g = p / 3;
        let mut start = || append(&mut self.nodes, OPS[g], Input(offset), Input(offset + 1));
        let root = if layout == Layout::Syntax {
            *self.roots[side][g].get_or_insert_with(start)
        } else {
            start()
        };
        let id = append(
            &mut self.nodes,
            OPS[p % 3],
            Current(root, 0),
            Input(offset + 2),
        );
        if share {
            self.macros[side][p] = Some(id);
        }
        id
    }
}

fn mine(t: &Programs, e: &Evidence) -> Checked<[[u8; 9]; 2]> {
    if e.unique.len() > 9 {
        return Err("growth budget");
    }
    let mut uses = [[0; 9]; 2];
    let mut accepted = [false; 243];
    for &(id, seen, yes) in &e.unique {
        if id >= 243 || accepted[id] || seen & !TRAIN != 0 || yes & !seen != 0 {
            return Err("untrusted growth evidence");
        }
        let mut fits = t
            .columns
            .iter()
            .enumerate()
            .filter(|(_, v)| **v & seen == yes);
        if fits.next().map(|(i, _)| i) != Some(id) || fits.next().is_some() {
            return Err("unresolved growth evidence");
        }
        accepted[id] = true;
        uses[0][id / 27] += 1;
        uses[1][id / 3 % 9] += 1;
    }
    Ok(uses)
}

fn verify(e: &Evidence, uses: &[[u8; 9]; 2], layout: Layout) -> Checked<usize> {
    if e.unique.is_empty() {
        return Ok(0);
    }
    let mut plan = Plan {
        nodes: Vec::with_capacity(e.unique.len() * 5),
        ..Default::default()
    };
    let mut exits = Vec::with_capacity(e.unique.len());
    for &(id, _, _) in &e.unique {
        let (l, r) = (id / 27, id / 3 % 9);
        let x = plan.insert(0, l, layout, uses[0][l]);
        let y = plan.insert(1, r, layout, uses[1][r]);
        let out = append(
            &mut plan.nodes,
            OPS[id % 3],
            Source::Current(x, 0),
            Source::Current(y, 0),
        );
        exits.push((id, out));
    }
    let units = plan.nodes.len();
    let mut ctx = Context {
        world: 0x5ad,
        episode: 0,
    };
    let mut net = Network::new(&plan.nodes, units, ctx)?;
    for i in 0..729 {
        let (r, k) = ternary(i, 6);
        ctx.episode = i as u64;
        net.reset(ctx);
        net.advance(ctx, Lanes::new(r, k), units)?;
        for &(id, out) in &exits {
            let (v, known) = net.output(out).ok_or("lost composed exit")?.parts();
            if (known & 1 != 0).then_some(v & 1 != 0) != (k == 63).then_some(truth(id, r)) {
                return Err("growth changed semantics");
            }
        }
    }
    Ok(units)
}

#[derive(Debug, PartialEq, Eq)]
struct Trial {
    candidates: usize,
    expanded: usize,
    proposed: usize,
    syntax: usize,
}

fn trial(t: &Programs, e: &Evidence) -> Checked<Trial> {
    let uses = mine(t, e)?;
    let counts = Trial {
        candidates: uses.iter().flatten().filter(|&&n| n >= 2).count(),
        expanded: verify(e, &uses, Layout::Expanded)?,
        proposed: verify(e, &uses, Layout::Proposed)?,
        syntax: verify(e, &uses, Layout::Syntax)?,
    };
    if counts.expanded != 5 * e.unique.len()
        || counts.syntax > counts.expanded
        || counts.proposed > counts.expanded
    {
        return Err("unexpected sharing cost");
    }
    Ok(counts)
}

pub(super) fn run(t: &Programs, e: &Evidence, seed: u64, step: u32) -> Checked<()> {
    let r = trial(t, e)?;
    // A strict unit saving is necessary before charging any evidence
    // or discovery costs. Even a pass here cannot install a candidate.
    let cheaper = r.proposed < r.syntax;
    println!(
        "growth,{seed},{step},{},{},{},{},{},{},{}",
        e.unique.len(),
        r.candidates,
        r.expanded,
        r.proposed,
        r.syntax,
        e.unique.len() * (1 + 8 + 8), // packed id, observed mask and replies
        cheaper
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_distinct_bound_and_verified_exits_count() {
        let t = super::super::programs::build().unwrap();
        let mut e = Evidence::default();
        for id in [0, 1, 2] {
            e.unique.push((id, TRAIN, t.columns[id] & TRAIN));
        }
        // Same syntax on different input lanes must use two macro bindings.
        assert_eq!(
            trial(&t, &e).unwrap(),
            Trial {
                candidates: 2,
                expanded: 15,
                proposed: 7,
                syntax: 7
            }
        );
        e.unique.push(e.unique[0]);
        assert!(trial(&t, &e).is_err());
        e.unique[3] = (13, TRAIN, t.columns[13] & TRAIN);
        assert!(trial(&t, &e).is_err());
        e.unique[3] = (3, TRAIN | 1, t.columns[3] & TRAIN);
        assert!(trial(&t, &e).is_err());
        e.unique.clear();
        assert_eq!(trial(&t, &e).unwrap().candidates, 0);
    }
}
