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
    challenge: Option<[u8; 9]>,
}
impl Plan {
    fn new(t: &Columns) -> Self {
        Self {
            challenge: None,
            yes: std::array::from_fn(|r| {
                indices(FULL)
                    .filter(|&i| t[i] >> r & 1 != 0)
                    .fold(0, |m, i| m | (1 << i))
            }),
        }
    }
    // Binary split nearest half. Lowest available row breaks ties and
    // pads the fixed budget unless there is a new cell to challenge.
    fn choose(&self, ids: u128, seen: u32) -> Checked<(u8, u32)> {
        if seen == u32::MAX {
            return Err("no available query");
        }
        if let Some(exits) = &self.challenge {
            if ids.count_ones() == 1 {
                let p = ids.trailing_zeros() as usize / 9;
                let cell = |r: usize| 1u8 << ((r >> 3) * 2 + usize::from(exits[p] >> (r & 7) & 1));
                let covered = indices(u128::from(seen)).fold(0u8, |m, r| m | cell(r));
                for r in 0..32 {
                    if covered & cell(r) == 0 {
                        return Ok((r as u8, r as u32 + 1));
                    }
                }
                return Ok((seen.trailing_ones() as u8, 32));
            }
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

fn panels() -> Checked<Vec<super::Panel>> {
    let source = audit(ALL, Mode::Expanded, ORIGINAL)?.columns;
    let mut banks = Vec::with_capacity(36);
    for a in 0..9 {
        for b in a + 1..9 {
            let trial = Trial::pair(&source, sources(a, 2), sources(b, 2))?;
            banks.push(build(trial.mask(), false)?);
        }
    }
    Ok(banks)
}

// Test-only truth source. Enumerate all mappings of (h,d,e) to one bit
// without exposing the mapping or the generating prefix to the plan.
fn continuation(p: usize, f: u32) -> u32 {
    (0..32).fold(0, |column, r| {
        let h = super::apply(
            p % 3,
            super::apply(p / 3, r & 1, (r >> 1) & 1),
            (r >> 2) & 1,
        );
        let cell = (r >> 3) * 2 + h;
        column | ((f >> cell) & 1) << r
    })
}

fn evaluate(
    full: &super::Panel,
    banks: &[super::Panel],
    targets: &[u32],
    challenge: bool,
) -> Checked<Summary> {
    let mut plan = Plan::new(&full.columns);
    if challenge {
        plan.challenge = Some(full.prefix_bits)
    }
    let mut summary = Summary::default();
    for &truth in targets {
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
        if full
            .columns
            .iter()
            .position(|&x| x == truth)
            .is_some_and(|id| ep.ids != 1 << id)
        {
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
        for bank in banks {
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

fn outside(full: &super::Panel) -> Vec<u32> {
    (0..9)
        .flat_map(|p| (0..256).map(move |f| continuation(p, f)))
        .filter(|col| !full.columns.contains(col))
        .collect()
}

pub(crate) fn run() -> Checked<()> {
    let full = build(ALL, true)?;
    let banks = panels()?;
    println!("source,challenge,targets,correct,wrong,abstain,contradictions,scans,bank_hits,replays,prefix5,prefix6,prefix7,program6,program7");
    for (name, targets) in [
        ("family", (0..81).map(teacher).collect::<Vec<_>>()),
        ("majority", (0..9).map(majority).collect()),
        ("outside", outside(&full)),
    ] {
        for challenge in [false, true] {
            let s = evaluate(&full, &banks, &targets, challenge)?;
            let Score {
                correct,
                wrong,
                abstain,
            } = s.score;
            println!(
                "{name},{challenge},{},{correct},{wrong},{abstain},{},{},{},{},{},{},{},{},{}",
                targets.len(),
                s.empty,
                s.scans,
                s.bank_hits,
                s.replays,
                s.prefix_depth[5],
                s.prefix_depth[6],
                s.prefix_depth[7],
                s.depth[6],
                s.depth[7]
            );
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_active_depth_and_replay() {
        let full = build(ALL, true).unwrap();
        let banks = panels().unwrap();
        let targets = outside(&full);
        assert_eq!(targets.len(), 2223);
        assert_eq!(
            targets
                .iter()
                .collect::<std::collections::BTreeSet<_>>()
                .len(),
            2095
        );
        for challenge in [false, true] {
            let s = evaluate(&full, &banks, &full.columns, challenge).unwrap();
            assert_eq!((s.depth[6], s.depth[7]), (47, 34));
            assert_eq!(&s.prefix_depth[5..8], &[36, 35, 10]);
            assert_eq!(
                s.score,
                Score {
                    correct: 81 * 24,
                    wrong: 0,
                    abstain: 0
                }
            );
            assert_eq!((s.replays, s.bank_hits), (729, 648));
            let shift = evaluate(&full, &banks, &targets, challenge).unwrap();
            assert_eq!(shift.replays, 9 * 2223);
            let result = (
                shift.empty,
                shift.score.correct,
                shift.score.wrong,
                shift.score.abstain,
            );
            assert_eq!(
                result,
                if challenge {
                    (1712, 9208, 3056, 41088)
                } else {
                    (1228, 16952, 6928, 29472)
                }
            );
        }
    }
    #[test]
    fn score_only_rows_held_by_both_policies() {
        let full = build(ALL, true).unwrap();
        let pad = Plan::new(&full.columns);
        let mut challenge = Plan::new(&full.columns);
        challenge.challenge = Some(full.prefix_bits);
        let mut baseline = Score::default();
        let mut challenged = Score::default();
        let mut changes = [0; 2];
        for y in outside(&full) {
            let read = |r: u8| y >> r & 1 != 0;
            let a = pad.episode(&[], read).unwrap();
            let b = challenge.episode(&[], read).unwrap();
            let observed_by_either = a.seen | b.seen;
            baseline.add(vote(&full.columns, a.ids), observed_by_either, y);
            challenged.add(vote(&full.columns, b.ids), observed_by_either, y);
            changes[0] += usize::from(a.ids != 0 && b.ids == 0);
            changes[1] += usize::from(a.ids == 0 && b.ids != 0);
        }
        assert_eq!(changes, [568, 84]);
        assert_eq!(
            baseline,
            Score {
                correct: 16591,
                wrong: 6360,
                abstain: 29060
            }
        );
        assert_eq!(
            challenged,
            Score {
                correct: 8855,
                wrong: 2972,
                abstain: 40184
            }
        );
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
