//! Candidate selection without task identity. A two-prefix proposal is
//! evaluated in shadow alongside a matched, transient syntax graph.
use super::{audit, mix64, sources, store::Trial, Checked, Mode, ALL, ORIGINAL};
#[path = "relevance/active.rs"]
pub(crate) mod active;
#[path = "relevance/credit.rs"]
pub(crate) mod credit;
#[path = "relevance/panel.rs"]
mod panel;
use panel::{build, Panel};

#[path = "relevance/curve.rs"]
pub(crate) mod curve;
#[path = "relevance/reuse.rs"]
pub(crate) mod reuse;

type Columns = [u32; 81];
const FULL: u128 = (1 << 81) - 1;
fn group(p: usize) -> u128 {
    511u128 << (9 * p)
}

fn indices(mut bits: u128) -> impl Iterator<Item = usize> {
    std::iter::from_fn(move || {
        if bits == 0 {
            return None;
        }
        let i = bits.trailing_zeros();
        bits &= bits - 1;
        Some(i as usize)
    })
}

#[derive(Clone, Copy, Default)]
struct Observations {
    seen: u32,
    yes: u32,
}

impl Observations {
    fn fit(self, t: &Columns, support: u128) -> u128 {
        indices(support)
            .filter(|&i| t[i] & self.seen == self.yes)
            .fold(0, |m, i| m | (1 << i))
    }
}

fn cut(i: u64) -> u32 {
    let mut rows: [u64; 32] = std::array::from_fn(|r| r as u64);
    rows.sort_unstable_by_key(|r| mix64(32 * i + r));
    rows[..8].iter().fold(0, |m, r| m | (1 << r))
}

fn prefixes(ids: u128) -> u16 {
    indices(ids).fold(0, |m, i| m | (1 << (i / 9)))
}

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
struct Vote {
    known: u32,
    yes: u32,
}
fn vote(t: &Columns, ids: u128) -> Vote {
    if ids == 0 {
        return Vote::default();
    }
    let (mut yes, mut no) = (u32::MAX, u32::MAX);
    for id in indices(ids) {
        yes &= t[id];
        no &= !t[id];
    }
    Vote {
        known: yes | no,
        yes,
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
struct Score {
    correct: u64,
    wrong: u64,
    abstain: u64,
}
impl Score {
    fn add(&mut self, v: Vote, seen: u32, y: u32) -> (u32, u32) {
        let held = v.known & !seen;
        let errors = held & (v.yes ^ y);
        let right = held & !errors;
        self.correct += u64::from(right.count_ones());
        self.wrong += u64::from(errors.count_ones());
        self.abstain += u64::from((!seen & !held).count_ones());
        (right, errors)
    }
}

#[derive(Clone, Copy, Default, Debug)]
struct Report {
    hits: [u64; 3],
    foreign: u64,
    certified: u64,
    full: Score,
    routed: Score,
    deployed: Score,
    lost: u64,
    extra: u64,
    comparisons: u64,
    unsafe_cases: u64,
}
impl Report {
    fn print(&self, name: &str) {
        let [empty, one, two] = self.hits;
        for (arm, result) in [
            ("full", self.full),
            ("local", self.routed),
            (
                if name == "dev" { "trial" } else { "frozen" },
                self.deployed,
            ),
        ] {
            println!(
                "{name},{arm},{empty},{one},{two},{},{},{},{},{},{},{},{},{}",
                self.foreign,
                self.certified,
                result.correct,
                result.wrong,
                result.abstain,
                self.lost,
                self.extra,
                self.unsafe_cases,
                self.comparisons
            );
        }
    }
}

// One or two supported prefixes. A sole local match is only a hypothesis.
// The complement check is charged separately from the unchecked route.
fn compare(
    pair: &Panel,
    matched: &Panel,
    full: &Panel,
    obs: Observations,
) -> Checked<(u128, u128, u128)> {
    let local = obs.fit(&pair.columns, pair.ids);
    let transient = obs.fit(&matched.columns, matched.ids);
    let exact = obs.fit(&full.columns, FULL);
    let outside = obs.fit(&full.columns, FULL & !pair.ids);
    if local != transient || (local | outside) != exact {
        return Err("candidate mismatch");
    }
    let route = if prefixes(local).count_ones() == 1 {
        local
    } else {
        local | outside
    };
    Ok((local, route, exact))
}

// Independent bit-parallel teacher fixture. Never passed to the selector.
fn apply(op: usize, a: u32, b: u32) -> u32 {
    match op {
        0 => a & b,
        1 => a | b,
        2 => a ^ b,
        _ => unreachable!(),
    }
}
fn teacher(id: usize) -> u32 {
    let x = apply(id / 27, 0xaaaa_aaaa, 0xcccc_cccc);
    let h = apply(id / 9 % 3, x, 0xf0f0_f0f0);
    apply(id % 3, apply(id / 3 % 3, h, 0xff00_ff00), 0xffff_0000)
}

// Separate source without the k/l composition. Majority of prefix,d,e.
fn majority(p: usize) -> u32 {
    (0..32).fold(0, |v, r| {
        let h = apply(p % 3, apply(p / 3, r & 1, (r >> 1) & 1), (r >> 2) & 1);
        let sum = h + ((r >> 3) & 1) + ((r >> 4) & 1);
        v | (u32::from(sum >= 2) << r)
    })
}

struct Pair {
    trial: Trial,
    archive: Panel,
    matched: Panel,
}
impl Pair {
    fn score(
        &self,
        full: &Panel,
        seen: u32,
        y: u32,
        source: Option<usize>,
        report: &mut Report,
    ) -> Checked<()> {
        let obs = Observations {
            seen,
            yes: y & seen,
        };
        let (local, route, exact) = compare(&self.archive, &self.matched, full, obs)?;
        let hit = prefixes(local);
        let count = hit.count_ones();
        report.hits[count as usize] += 1;
        report.comparisons += 18 + if count == 1 { 0 } else { 63 };
        if count == 1 {
            report.certified += u64::from(route == exact);
            if let Some(p) = source {
                report.foreign += u64::from(hit >> p & 1 == 0)
            }
        }
        let base = vote(&full.columns, exact);
        let proposed = if count == 1 {
            vote(&self.archive.columns, route)
        } else {
            base
        };
        let (right, errors) = report.full.add(base, seen, y);
        let (r, e) = report.routed.add(proposed, seen, y);
        report.lost += u64::from((right & !r).count_ones());
        report.extra += u64::from((e & !errors).count_ones());
        report.unsafe_cases += u64::from(e & !errors != 0);
        let deployed = if self.trial.mask() == 0 {
            base
        } else {
            proposed
        };
        report.deployed.add(deployed, seen, y);
        Ok(())
    }
}

// Costs common to both arms (identical supports, votes, lookup and
// fallback) cancel. Charge a cold image replay plus its trusted digest.
// Topology bytes are the input to the Network hash, not resident memory.
fn economical(archive: usize, syntax: usize, image: usize) -> bool {
    let replay = 81 * ((2 * 14 + 73) + (14 + 77));
    let calls = 243 * archive + replay;
    let bytes = 60 * archive + image + 32;
    calls < 243 * syntax && bytes <= 60 * syntax
}

fn census() -> Checked<([Report; 3], usize, usize, usize)> {
    let table = audit(ALL, Mode::Expanded, ORIGINAL)?.columns;
    let full = build(ALL, true)?;
    if full.ids != FULL || full.units != 120 || full.columns != std::array::from_fn(teacher) {
        return Err("invalid full graph");
    }
    if (0..9).any(|p| full.columns.contains(&majority(p))) {
        return Err("unexpected in-family stressor");
    }
    let mut pairs = Vec::with_capacity(36);
    let (mut bytes, mut syntax_units) = (0, 0);
    for a in 0..9 {
        for b in a + 1..9 {
            let trial = Trial::pair(&table, sources(a, 2), sources(b, 2))?;
            let archive = build(trial.mask(), false)?;
            let matched = build((1 << a) | (1 << b), true)?;
            if archive.ids != matched.ids
                || archive.columns != matched.columns
                || indices(archive.ids).any(|i| archive.columns[i] != full.columns[i])
            {
                return Err("unmatched controls");
            }
            syntax_units += matched.units;
            bytes += trial.bytes();
            pairs.push(Pair {
                trial,
                archive,
                matched,
            });
        }
    }
    let mut reports = [Report::default(); 3];
    let mut admitted = 0;
    for (split, report) in reports.iter_mut().enumerate() {
        let masks: [u32; 256] = std::array::from_fn(|i| cut((256 * split + i) as u64));
        for pair in &mut pairs {
            let before = *report;
            for id in 0..if split == 2 { 9 } else { 81 } {
                if split < 2 && usize::from(id % 3 != 0) != split {
                    continue;
                }
                let (y, p) = if split == 2 {
                    (majority(id), None)
                } else {
                    (teacher(id), Some(id / 9))
                };
                for &seen in &masks {
                    pair.score(&full, seen, y, p, report)?;
                }
            }
            if split == 0 {
                // Pareto gate. Fitting/lookup cannot save work over the same
                // transient support. Reject on any regression or added cost.
                let safe = report.extra == before.extra && report.lost == before.lost;
                let cheaper =
                    economical(pair.archive.units, pair.matched.units, pair.trial.bytes());
                if safe && cheaper {
                    admitted += 1
                } else {
                    for p in indices(u128::from(pair.trial.mask())) {
                        pair.trial.sleep(&table, p)?;
                    }
                    if pair.trial.mask() != 0 || pair.trial.bytes() != 139 {
                        return Err("dormancy mismatch");
                    }
                }
            }
        }
    }
    Ok((reports, admitted, bytes, syntax_units))
}

pub(crate) fn run() -> Checked<()> {
    let (reports, admitted, bytes, syntax_units) = census()?;
    println!("split,arm,zero,one,two,foreign,certified,correct,wrong,abstain,local_lost,local_extra,local_unsafe_cases,local_fit_checks");
    for (name, report) in ["dev", "held", "majority"].into_iter().zip(reports) {
        report.print(name)
    }
    eprintln!("admitted_pairs={admitted} image_bytes={bytes} syntax_units={syntax_units}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fixed_masks_and_support() {
        let mut cuts: Vec<_> = (0..768).map(cut).collect();
        assert!(cuts.iter().all(|c| c.count_ones() == 8));
        cuts.sort_unstable();
        cuts.dedup();
        assert_eq!(cuts.len(), 768);
        let panel = build(ALL, true).unwrap();
        assert_eq!(panel.columns, std::array::from_fn(teacher));
        for (i, col) in panel.columns.iter().enumerate() {
            assert!(!panel.columns[..i].contains(col));
        }
        assert!(!economical(28, 27, 117));
        assert!(economical(28, 120, 117));
        assert!(!economical(28, 120, 6000));
        assert_eq!(vote(&panel.columns, 0), Vote::default());
    }

    #[test]
    fn unique_local_match_can_miss_every_hidden_bit() {
        let t = build(ALL, true).unwrap().columns;
        for (id, a, b, seen, wrong) in [
            (8, 2, 4, 0x81818181, 24),
            (62, 5, 8, 0x09606009, 20),
            (80, 0, 1, 0x09904890, 18),
            (17, 0, 4, 0x1110c118, 8),
            (6, 1, 3, 0x80780007, 24),
        ] {
            let target = teacher(id);
            let obs = Observations {
                seen,
                yes: target & seen,
            };
            let ids = obs.fit(&t, group(a) | group(b));
            assert_eq!(ids.count_ones(), 1);
            let mut s = Score::default();
            s.add(vote(&t, ids), seen, target);
            assert_eq!(s.wrong, wrong);
            assert_eq!(obs.fit(&t, FULL) & (1 << id), 1 << id);
        }
        // Unmodeled d/e exchange defeats even global uniqueness.
        let y = 0x9f60ff00;
        let obs = Observations {
            seen: 0x18188403,
            yes: y & 0x18188403,
        };
        assert_eq!(obs.fit(&t, FULL), 1 << 26);
        assert_eq!((t[26] ^ y).count_ones(), 20);
    }

    #[test]
    fn independent_relevance_counts() {
        let ([dev, held, stress], admitted, bytes, units) = census().unwrap();
        assert_eq!((admitted, bytes, units), (0, 4212, 999));
        assert_eq!(dev.hits, [81430, 96572, 70830]);
        assert_eq!(
            (dev.foreign, dev.certified, dev.unsafe_cases),
            (64143, 6136, 63209)
        );
        assert_eq!(
            (dev.full.correct, dev.routed.correct, dev.routed.wrong),
            (4199508, 4551621, 222444)
        );
        assert_eq!(held.hits, [218571, 182338, 96755]);
        assert_eq!(
            (held.foreign, held.certified, held.unsafe_cases),
            (104903, 26408, 103949)
        );
        assert_eq!(
            held.full,
            Score {
                correct: 8633700,
                wrong: 0,
                abstain: 3310236
            }
        );
        assert_eq!(
            held.routed,
            Score {
                correct: 9248866,
                wrong: 430412,
                abstain: 2264658
            }
        );
        assert_eq!(held.deployed, held.full);
        assert_eq!(stress.deployed, stress.full);
        assert!(stress.full.wrong > 0 && stress.extra > 0);
    }
}
