//! Choose observations using learned pair preferences. Only contradictions
//! on an observed row can remove a candidate, even if a preference is wrong.
use super::{primitive, programs::truth, teachers, Checked, Model, Programs, World, ODD};
use std::cmp::Reverse;

#[path = "robust.rs"]
pub(crate) mod robust;

pub(super) const TRAIN: u64 = 0xaa00_aa00_aa00_aa00;
const PAIRS: [(usize, usize); 3] = [(0, 1), (0, 2), (1, 2)];
const NAMES: [&str; 6] = [
    "cold",
    "recent",
    "reversed",
    "syntax12",
    "cumulative",
    "shuffled",
];

#[derive(Clone, Copy, Default)]
struct Prior(u16, u16);
impl Prior {
    fn has(self, id: usize) -> bool {
        self.0 >> (id / 27) & 1 != 0 && self.1 >> (id / 3 % 9) & 1 != 0
    }
}

struct Search {
    ids: Vec<usize>,
    seen: u64,
    yes: u64,
    probes: usize,
    scans: usize,
}

fn select(columns: &[u64], s: &mut Search, preferred: &impl Fn(usize) -> bool) -> Option<u8> {
    let mut rows = TRAIN & !s.seen;
    let mut best = None;
    while rows != 0 {
        let row = rows.trailing_zeros() as u8;
        rows &= rows - 1;
        let (mut yes, mut py, mut pn) = (0, 0, 0);
        for &id in &s.ids {
            let on = (columns[id] >> row & 1) as usize;
            yes += on;
            if preferred(id) {
                py += on;
                pn += 1 - on;
            }
        }
        s.scans += s.ids.len();
        let no = s.ids.len() - yes;
        if yes * no > 0 {
            let score = (py * no + pn * yes, yes * no, Reverse(row));
            best = Some(best.map_or(score, |b| score.max(b)));
        }
    }
    best.map(|(_, _, Reverse(row))| row)
}

fn search(t: &Programs, prior: Prior, answer: impl Fn(u8) -> bool) -> Search {
    query(&t.columns, |id| prior.has(id), answer)
}

fn query(
    columns: &[u64],
    preferred: impl Fn(usize) -> bool,
    answer: impl Fn(u8) -> bool,
) -> Search {
    let mut s = Search {
        ids: (0..columns.len()).collect(),
        seen: 0,
        yes: 0,
        probes: 0,
        scans: 0,
    };
    while s.ids.len() > 1 {
        let Some(row) = select(columns, &mut s, &preferred) else {
            break;
        };
        let reply = answer(row);
        s.seen |= 1 << row;
        s.yes |= u64::from(reply) << row;
        s.probes += s.ids.len();
        s.ids.retain(|&id| (columns[id] >> row & 1 != 0) == reply);
    }
    s
}

fn vote(columns: &[u64], ids: &[usize]) -> (u64, u64) {
    if ids.is_empty() {
        return (0, 0);
    }
    let mut yes = u64::MAX;
    let mut no = u64::MAX;
    for &id in ids {
        yes &= columns[id];
        no &= !columns[id];
    }
    (yes | no, yes)
}

#[derive(Default, Clone, Copy)]
struct Work {
    labels: usize,
    wins: usize,
    losses: usize,
    probes: usize,
    scans: usize,
}

#[derive(Default)]
pub(super) struct Evidence {
    // At most nine distinct requests per world, no duplicates counted.
    pub unique: Vec<(usize, u64, u64)>,
    pub abstain: usize,
    work: [Work; 6],
}

impl Evidence {
    fn task(&mut self, t: &Programs, target: usize, policies: [Prior; 6]) -> Checked<()> {
        let mut cold = 0;
        for (i, p) in policies.into_iter().enumerate() {
            let s = search(t, p, |r| truth(target, r));
            let labels = s.seen.count_ones() as usize;
            let w = &mut self.work[i];
            if i == 0 {
                cold = labels;
            }
            w.labels += labels;
            w.wins += usize::from(labels < cold);
            w.losses += usize::from(labels > cold);
            w.probes += s.probes;
            w.scans += s.scans;
            // Only the judge can read the entire table after the search.
            let expected = t.columns[target];
            let oracle = (0..243).filter(|&j| (t.columns[j] ^ expected) & TRAIN == 0);
            if s.seen & !TRAIN != 0 || !oracle.eq(s.ids.iter().copied()) {
                return Err("unverified composition");
            }
            let (known, yes) = vote(&t.columns, &s.ids);
            if (yes ^ expected) & known != 0 {
                return Err("wrong held vote");
            }
            if i == 1 {
                self.abstain += (!TRAIN & !known).count_ones() as usize;
                if let [id] = s.ids.as_slice() {
                    if self.unique.iter().any(|e| e.0 == *id) {
                        return Err("duplicate composition");
                    }
                    self.unique.push((*id, s.seen, s.yes));
                }
            }
        }
        Ok(())
    }

    pub(super) fn print(&self, seed: u64, stage: u32) {
        for (arm, w) in NAMES.into_iter().zip(self.work) {
            println!(
                "compose,{seed},{stage},{arm},{},{},{},{},{},{},{}",
                w.labels,
                w.wins,
                w.losses,
                w.scans,
                w.probes,
                self.unique.len(),
                self.abstain
            );
        }
    }
}

// Cheap control supplied exactly one clean observation per training row.
// It never sees a composed target or any held primitive row.
fn calibration(id: usize, t: &Programs) -> Checked<u16> {
    let mut m = Model::default();
    for row in ODD {
        m.observe(row, primitive(id, row))?;
    }
    Ok(m.fits(&t.primitives, false))
}

pub(super) fn run(t: &Programs, w: &World, seed: u64, step: u32) -> Checked<Evidence> {
    let active = teachers(seed, step > 100_000 && step <= 550_000);
    let recent = w.skills.map(|m| m.fits(&t.primitives, true));
    let old = w.skills.map(|m| m.fits(&t.primitives, false));
    let wrong = w.shuffled.map(|m| m.fits(&t.primitives, true));
    let mut small = [0; 3];
    for (m, id) in small.iter_mut().zip(active) {
        *m = calibration(id, t)?;
    }
    let mut evidence = Evidence::default();
    for (a, b) in PAIRS {
        let policies = [
            Prior::default(),
            Prior(recent[a], recent[b]),
            Prior(recent[b], recent[a]),
            Prior(small[a], small[b]),
            Prior(old[a], old[b]),
            Prior(wrong[a], wrong[b]),
        ];
        for op in 0..3 {
            evidence.task(t, 27 * active[a] + 3 * active[b] + op, policies)?;
        }
    }
    Ok(evidence)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scalar_census_and_wrong_priors() {
        let t = super::super::programs::build().unwrap();
        let mut labels = [0usize; 3];
        let mut probes = [0usize; 3];
        let mut unique = 0;
        let mut unknown = 0;
        for id in 0..243 {
            let p = Prior(1 << (id / 27), 1 << (id / 3 % 9));
            for (i, arm) in [Prior::default(), p, Prior(p.1, p.0)]
                .into_iter()
                .enumerate()
            {
                let s = search(&t, arm, |r| {
                    assert_eq!(r & 9, 9);
                    truth(id, r)
                });
                labels[i] += s.seen.count_ones() as usize;
                probes[i] += s.probes;
                let oracle = (0..243).filter(|&j| (t.columns[j] ^ t.columns[id]) & TRAIN == 0);
                assert!(oracle.eq(s.ids.iter().copied()));
                if i == 0 {
                    unique += usize::from(s.ids.len() == 1);
                    unknown += (!TRAIN & !vote(&t.columns, &s.ids).0).count_ones();
                }
            }
        }
        assert_eq!(labels, [1910, 1508, 1875]);
        assert_eq!(probes, [120016, 105097, 120942]);
        assert_eq!((unique, unknown), (193, 792));
    }
    #[test]
    fn preferred_fit_cannot_override_a_dissent() {
        let t = super::super::programs::build().unwrap();
        let p = Prior(1, 1 << 4);
        let a = search(&t, p, |r| truth(13, r));
        let b = search(&t, p, |r| truth(40, r));
        assert_eq!((a.seen, &a.ids), (b.seen, &b.ids));
        assert_eq!(a.ids.len(), 18);
        assert_ne!(truth(13, 4), truth(40, 4));
        assert_eq!(vote(&t.columns, &a.ids).0 & (1 << 4), 0);
        assert_eq!(vote(&t.columns, &[]), (0, 0));
    }
    #[test]
    fn twelve_source_labels_reach_the_same_queries() {
        let t = super::super::programs::build().unwrap();
        let mut total = [0; 6];
        let mut unique = 0;
        let mut skipped = 0;
        for seed in super::super::SEEDS {
            let mut w = World::new();
            w.study(seed, 0, 10000).unwrap();
            let e = run(&t, &w, seed, 10000).unwrap();
            unique += e.unique.len();
            skipped += e.abstain;
            for (s, m) in total.iter_mut().zip(e.work) {
                *s += m.labels;
            }
        }
        assert_eq!(&total[..5], &[279, 212, 277, 212, 212]);
        assert_eq!((unique, skipped), (31, 98));
    }
}
