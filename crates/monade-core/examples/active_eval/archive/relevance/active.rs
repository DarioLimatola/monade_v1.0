//! Choose measurements by the current version space only. Bind to a
//! stored prefix only after excluding every alternative, even off-bank.
use super::{
    audit, build, indices, majority, prefixes, sources, teacher, vote, Checked, Columns, Mode,
    Score, Trial, ALL, FULL, ORIGINAL,
};

const BUDGET: usize = 8;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Answer {
    row: u8,
    positive: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Episode {
    history: [Answer; BUDGET],
    ids: u128,
    seen: u32,
    first_prefix: Option<usize>,
    first_program: Option<usize>,
    scans: u32,
}

struct Plan {
    yes: [u128; 32],
}
impl Plan {
    fn new(t: &Columns) -> Self {
        Self {
            yes: std::array::from_fn(|r| {
                indices(FULL)
                    .filter(|&i| t[i] >> r & 1 != 0)
                    .fold(0, |m, i| m | (1 << i))
            }),
        }
    }
    // Binary split nearest half. Lowest available row breaks ties and
    // pads the fixed measurement budget after resolution or contradiction.
    fn choose(&self, ids: u128, seen: u32) -> Checked<(u8, u32)> {
        if seen == u32::MAX {
            return Err("no available query");
        }
        if ids.count_ones() <= 1 {
            return Ok((seen.trailing_ones() as u8, 0));
        }
        let row = (0..32)
            .filter(|i| seen >> i & 1 == 0)
            .min_by_key(|&i| {
                ids.count_ones()
                    .abs_diff(2 * (self.yes[i] & ids).count_ones())
            })
            .ok_or("no query")?;
        Ok((row as u8, (!seen).count_ones()))
    }

    fn episode(&self, prior: &[Answer], mut measure: impl FnMut(u8) -> bool) -> Checked<Episode> {
        if prior.len() > BUDGET {
            return Err("long relevance transcript");
        }
        let mut ep = Episode {
            history: [Answer::default(); BUDGET],
            ids: FULL,
            seen: 0,
            first_prefix: None,
            first_program: None,
            scans: 0,
        };
        for i in 0..BUDGET {
            let (row, scans) = self.choose(ep.ids, ep.seen)?;
            let positive = match prior.get(i) {
                Some(a) if a.row == row => a.positive,
                Some(_) => return Err("inconsistent query order"),
                None => measure(row),
            };
            let yes = self.yes[usize::from(row)];
            ep.ids &= if positive { yes } else { !yes };
            ep.seen |= 1 << row;
            ep.history[i] = Answer { row, positive };
            ep.scans += scans;
            if prefixes(ep.ids).count_ones() == 1 {
                ep.first_prefix.get_or_insert(i + 1);
            }
            if ep.ids.count_ones() == 1 {
                ep.first_program.get_or_insert(i + 1);
            }
        }
        Ok(ep)
    }
}

#[derive(Default, Debug)]
struct Summary {
    depth: [usize; 9],
    prefix_depth: [usize; 9],
    score: Score,
    scans: u64,
    empty: usize,
    bank_hits: usize,
    replays: usize,
}

fn evaluate(stress: bool) -> Checked<Summary> {
    let full = build(ALL, true)?;
    let plan = Plan::new(&full.columns);
    let source = audit(ALL, Mode::Expanded, ORIGINAL)?.columns;
    let mut banks = Vec::with_capacity(36);
    for a in 0..9 {
        for b in a + 1..9 {
            let trial = Trial::pair(&source, sources(a, 2), sources(b, 2))?;
            banks.push(build(trial.mask(), false)?);
        }
    }
    let mut summary = Summary::default();
    for id in 0..if stress { 9 } else { 81 } {
        let truth = if stress { majority(id) } else { teacher(id) };
        let read = |r: u8| truth >> r & 1 != 0;
        let ep = plan.episode(&[], read)?;
        if ep.seen.count_ones() != BUDGET as u32 {
            return Err("repeated query");
        }
        // Verify each replay by rebuilding solely from the answers so far.
        for n in 0..=BUDGET {
            let mut fresh = 0;
            let replay = plan.episode(&ep.history[..n], |r| {
                fresh += 1;
                read(r)
            })?;
            if replay != ep || fresh + n != BUDGET {
                return Err("relevance replay mismatch");
            }
            summary.replays += 1;
        }
        if !stress && ep.ids != 1 << id {
            return Err("failed to isolate program");
        }
        if ep.ids == 0 {
            summary.empty += 1
        }
        if let Some(n) = ep.first_program {
            summary.depth[n] += 1
        }
        if let Some(n) = ep.first_prefix {
            summary.prefix_depth[n] += 1
        }
        summary.scans += u64::from(ep.scans);
        let reference = vote(&full.columns, ep.ids);
        summary.score.add(reference, ep.seen, truth);
        // Counterfactual availability only. The development gate does not
        // approve these banks. A contradiction after early resolution vetoes reuse.
        for bank in &banks {
            if prefixes(ep.ids).count_ones() == 1 && ep.ids & !bank.ids == 0 {
                summary.bank_hits += 1;
                if vote(&bank.columns, ep.ids) != reference {
                    return Err("active reuse mismatch");
                }
            }
        }
    }
    Ok(summary)
}

pub(crate) fn run() -> Checked<()> {
    println!("source,first_prefix,depth,teachers");
    for (name, stress) in [("family", false), ("majority", true)] {
        let s = evaluate(stress)?;
        for (prefix, counts) in [(true, s.prefix_depth), (false, s.depth)] {
            for (depth, count) in counts.iter().enumerate().skip(1) {
                println!("{name},{prefix},{depth},{count}");
            }
        }
        eprintln!(
            "{name} score={:?} empty={} scans={} bank_hits={} replays={}",
            s.score, s.empty, s.scans, s.bank_hits, s.replays
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_active_depth_and_replay() {
        let s = evaluate(false).unwrap();
        assert_eq!((s.depth[6], s.depth[7]), (47, 34));
        assert_eq!(
            s.score,
            Score {
                correct: 81 * 24,
                wrong: 0,
                abstain: 0
            }
        );
        assert_eq!((s.replays, s.bank_hits), (729, 648));
        let shift = evaluate(true).unwrap();
        assert_eq!(shift.replays, 81);
        assert!(shift.empty > 0 || shift.score.wrong > 0);
    }
    #[test]
    fn no_hidden_lookahead() {
        let plan = Plan::new(&build(ALL, true).unwrap().columns);
        let mut ep = plan.episode(&[], |r| teacher(5) >> r & 1 != 0).unwrap();
        // Differing unqueried rows cannot influence the trace.
        assert_eq!(
            plan.episode(&[], |r| (teacher(5) ^ !ep.seen) >> r & 1 != 0)
                .unwrap(),
            ep
        );
        ep.history[2].row = ep.history[1].row;
        assert!(plan
            .episode(&ep.history[..3], |_| panic!("read past malformed history"))
            .is_err());
        assert!(plan.episode(&[Answer::default(); 9], |_| false).is_err());
    }
    #[test]
    fn sixteen_distinct_observations_are_necessary_for_a_common_fixed_design() {
        let t = build(ALL, true).unwrap().columns;
        let mut covered = 0;
        for bits in 0..8 {
            let code = |i: usize| 1 - ((bits >> i) & 1usize);
            let id = 9 * code(0) + 3 * code(1) + code(2);
            for (a, b, block) in [(0, 27, 6u32), (27, 54, 8u32)] {
                let delta = t[id + a] ^ t[id + b];
                assert_eq!(delta, block << (4 * bits));
                assert_eq!(covered & delta, 0);
                covered |= delta;
            }
        }
        // One observation in each of these sixteen disjoint blocks suffices.
        let mask = 0xaaaa_aaaau32;
        for (i, column) in t.iter().enumerate() {
            assert!(t[..i].iter().all(|other| (column ^ other) & mask != 0));
        }
    }
}
