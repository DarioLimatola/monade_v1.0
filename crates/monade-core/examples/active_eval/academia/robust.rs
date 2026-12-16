//! Hidden pairings and layouts. Only source observations can be corrupted.
//! Search sees the two-layout library, a frozen preference and clean replies.
use super::super::{consensus, mix64, programs, Score};
use super::{primitive, query, teachers, truth, vote, Checked, Model, Programs, TRAIN};
use crate::academia::ODD;

const SEEDS: [u64; 8] = [101, 127, 149, 173, 197, 223, 251, 277];
const CONDITIONS: [&str; 4] = ["clean", "missing", "noisy", "both"];
const POLICIES: [&str; 6] = ["cold", "cal12", "first", "cum", "recent", "shuffle"];

fn cross(row: u8) -> u8 {
    (row & !18) | ((row & 2) << 3) | ((row & 16) >> 3)
}

// The scalar judge binds the wires directly, independently of cross().
fn judge(id: usize, row: u8) -> bool {
    if id < 243 {
        return truth(id, row);
    }
    let [a, b, c, d, e, f] = std::array::from_fn(|i| (row >> i) & 1);
    truth(id - 243, a | e << 1 | c << 2 | d << 3 | b << 4 | f << 5)
}

fn library(t: &Programs) -> Checked<[u64; 486]> {
    let mut columns = [0; 486];
    columns[..243].copy_from_slice(&t.columns);
    for (id, col) in columns.iter_mut().enumerate() {
        for row in 0..64 {
            if id >= 243 {
                *col |= ((t.columns[id - 243] >> cross(row)) & 1) << row;
            }
            if (*col >> row & 1 != 0) != judge(id, row) {
                return Err("unverified layout");
            }
        }
    }
    Ok(columns)
}

// A pair is preferred if two different source slots support its two
// primitives. Multiple supporting assignments do not add votes.
fn union(masks: [u16; 3]) -> [bool; 81] {
    std::array::from_fn(|pair| {
        masks.iter().enumerate().any(|(i, left)| {
            left >> (pair / 9) & 1 != 0
                && masks
                    .iter()
                    .enumerate()
                    .any(|(j, right)| i != j && right >> (pair % 9) & 1 != 0)
        })
    })
}

#[derive(Default)]
struct Source {
    masks: [u16; 3],
    labels: usize,
    flips: usize,
}

fn study(t: &Programs, seed: u64, condition: &str, policy: &str) -> Checked<Source> {
    let rounds = match policy {
        "cold" => 0,
        "cal12" | "first" => 1,
        "cum" | "recent" | "shuffle" => 7,
        _ => return Err("unknown policy"),
    };
    let omit = policy != "cal12" && matches!(condition, "missing" | "both");
    let noise = policy != "cal12" && matches!(condition, "noisy" | "both");
    let mut source = Source::default();
    for (slot, id) in teachers(seed, false).into_iter().enumerate() {
        let mut m = Model::default();
        for round in 0..rounds {
            for row in ODD {
                if omit && row == ODD[(seed as usize + slot) % 4] {
                    continue;
                }
                let key = seed << 16 | round << 8 | (slot as u64) << 4 | u64::from(row);
                let flip = noise && mix64(key) & 7 == 0;
                let cue = if policy == "shuffle" { row ^ 6 } else { row };
                m.observe(cue, primitive(id, row) ^ flip)?;
                source.labels += 1;
                source.flips += usize::from(flip);
            }
        }
        source.masks[slot] = m.fits(&t.primitives, policy == "recent");
    }
    Ok(source)
}

impl Source {
    fn report(&self, t: &Programs, seed: u64, condition: &str, policy: &str) {
        let (mut exact, mut wrong, mut excluded) = (0, 0, 0);
        let mut held = Score::default();
        for (mask, id) in self.masks.into_iter().zip(teachers(seed, false)) {
            exact += usize::from(mask == 1 << id);
            excluded += usize::from(mask >> id & 1 == 0);
            wrong += usize::from(mask.is_power_of_two() && mask != 1 << id);
            for row in [0, 2, 4, 6] {
                held.record(consensus(&t.primitives, mask, row), primitive(id, row));
            }
        }
        println!(
            "source,{seed},{condition},{policy},{},{},{exact},{wrong},{},{},{},{excluded}",
            self.labels, self.flips, held.correct, held.wrong, held.skip
        );
    }
}

#[derive(Default)]
struct Panel {
    work: super::Work,
    unique: usize,
    layout: usize,
    skip: usize,
}

fn panel(
    columns: &[u64; 486],
    targets: &[usize; 9],
    preferred: &[bool; 81],
    cold: &mut [usize; 9],
    baseline: bool,
) -> Checked<Panel> {
    let mut result = Panel::default();
    for (&id, reference) in targets.iter().zip(cold) {
        let s = query(columns, |j| preferred[j / 3 % 81], |row| judge(id, row));
        let oracle = (0..486).filter(|&j| (columns[j] ^ columns[id]) & TRAIN == 0);
        if s.seen & !TRAIN != 0 || !oracle.eq(s.ids.iter().copied()) {
            return Err("hidden layout lost a fit");
        }
        let (known, yes) = vote(columns, &s.ids);
        if (yes ^ columns[id]) & known != 0 {
            return Err("wrong robust answer");
        }
        result.skip += (!known & !TRAIN).count_ones() as usize;
        result.unique += usize::from(s.ids.len() == 1);
        result.layout += usize::from(s.ids.iter().all(|&j| j / 243 == id / 243));
        let n = s.seen.count_ones() as usize;
        if baseline {
            *reference = n;
        }
        result.work.labels += n;
        result.work.wins += usize::from(n < *reference);
        result.work.losses += usize::from(n > *reference);
        result.work.probes += s.probes;
        result.work.scans += s.scans;
    }
    Ok(result)
}

fn tasks(seed: u64, layout: usize) -> [usize; 9] {
    let [a, b, c] = teachers(seed, false);
    std::array::from_fn(|i| {
        let (l, r) = [(b, a), (c, a), (c, b)][i / 3];
        layout * 243 + l * 27 + r * 3 + i % 3
    })
}

pub(crate) fn run() -> Checked<()> {
    let t = programs::build()?;
    let columns = library(&t)?;
    println!("library,486,16,48,{}", t.units * 729);
    for seed in SEEDS {
        for condition in CONDITIONS {
            let mut cold = [[0; 9]; 2];
            for policy in POLICIES {
                let source = study(&t, seed, condition, policy)?;
                let preferred = if policy == "cold" {
                    [false; 81]
                } else {
                    union(source.masks)
                };
                source.report(&t, seed, condition, policy);
                for (layout, reference) in cold.iter_mut().enumerate() {
                    let p = panel(
                        &columns,
                        &tasks(seed, layout),
                        &preferred,
                        reference,
                        policy == "cold",
                    )?;
                    let w = p.work;
                    println!(
                        "panel,{seed},{condition},{layout},{policy},{},{},{},{},{},{},{},{}",
                        w.labels, w.scans, w.probes, p.unique, p.skip, w.wins, w.losses, p.layout
                    );
                }
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn union_has_no_slot_order_or_layout_hint() {
        let p = union([1, 4, 256]);
        assert_eq!(p, union([256, 1, 4]));
        assert_eq!(p, union([4, 1, 256]));
        assert_eq!(p.iter().filter(|&&b| b).count(), 6);
        assert!(p[2] && p[18]);
        assert!(!p[0] && !p[80]);
        assert!(union([1, 1, 2])[0]);
        assert!(!union([3, 4, 8])[1]);
    }

    #[test]
    fn layout_is_involutive_and_tested_crossings_are_new() {
        let c = library(&programs::build().unwrap()).unwrap();
        for r in 0..64 {
            assert_eq!(cross(cross(r)), r);
            assert_eq!(TRAIN >> r & 1, TRAIN >> cross(r) & 1);
        }
        let targets: BTreeSet<_> = SEEDS.into_iter().flat_map(|seed| tasks(seed, 1)).collect();
        assert_eq!(targets.len(), 66);
        assert!(targets.iter().all(|&id| !c[..243].contains(&c[id])));
        assert_eq!(c.iter().collect::<BTreeSet<_>>().len(), 483);
        assert_eq!(
            c.iter().map(|&v| v & TRAIN).collect::<BTreeSet<_>>().len(),
            382
        );
    }

    #[test]
    fn adverse_preference_keeps_full_on_every_target() {
        let c = library(&programs::build().unwrap()).unwrap();
        let (mut unique, mut skips) = (0, 0);
        for id in 0..486 {
            let s = query(
                &c,
                |j| j == 13,
                |r| {
                    assert_ne!(TRAIN & (1 << r), 0);
                    judge(id, r)
                },
            );
            assert!((0..486)
                .filter(|&j| (c[j] ^ c[id]) & TRAIN == 0)
                .eq(s.ids.iter().copied()));
            let (known, yes) = vote(&c, &s.ids);
            assert_eq!((yes ^ c[id]) & known, 0);
            unique += usize::from(s.ids.len() == 1);
            skips += (!known & !TRAIN).count_ones();
            if id == 256 {
                assert!(s.ids.contains(&13));
                assert_ne!(judge(13, 2), judge(id, 2));
                assert_eq!(known & (1 << 2), 0);
            }
        }
        assert_eq!((unique, skips), (336, 2824));
    }

    #[test]
    fn noisy_sources_and_missing_support_are_distinct() {
        let t = programs::build().unwrap();
        for (condition, ids, flips) in [
            ("clean", [24, 24, 24], 0),
            ("missing", [13, 13, 13], 0),
            ("noisy", [16, 23, 20], 88),
            ("both", [11, 13, 12], 65),
        ] {
            let mut observed = [0; 3];
            let mut changed = 0;
            for seed in SEEDS {
                let clean = study(&t, seed, condition, "cal12").unwrap();
                assert_eq!(clean.labels, 12);
                assert_eq!(clean.masks, teachers(seed, false).map(|id| 1 << id));
                for (i, p) in ["first", "cum", "recent"].into_iter().enumerate() {
                    let s = study(&t, seed, condition, p).unwrap();
                    if p == "cum" {
                        changed += s.flips;
                    }
                    observed[i] += s
                        .masks
                        .iter()
                        .zip(clean.masks)
                        .filter(|(m, k)| **m == *k)
                        .count();
                }
            }
            assert_eq!((observed, changed), (ids, flips));
        }
    }

    #[test]
    fn paired_source_charge_and_cold_reference() {
        let t = programs::build().unwrap();
        let c = library(&t).unwrap();
        let mut totals = [0; 5];
        for seed in SEEDS {
            let source = study(&t, seed, "clean", "first").unwrap();
            totals[0] += source.labels;
            for layout in 0..2 {
                let ids = tasks(seed, layout);
                let mut reference = [0; 9];
                let cold = panel(&c, &ids, &[false; 81], &mut reference, true).unwrap();
                let first = panel(&c, &ids, &union(source.masks), &mut reference, false).unwrap();
                totals[1 + layout] += cold.work.labels;
                totals[3 + layout] += first.work.labels;
                assert_eq!(
                    (cold.unique, cold.skip, cold.layout),
                    (first.unique, first.skip, first.layout)
                );
            }
        }
        assert_eq!(totals, [96, 608, 603, 544, 540]);
    }
}
