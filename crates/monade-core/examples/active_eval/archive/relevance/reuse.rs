//! A request names the two prefixes to materialize, never the answer.
//! Repeated construction is measured separately from choosing a prefix.
use super::{
    audit, cut, majority, panel::bound, sources, teacher, vote, Checked, Mode, Observations, Panel,
    Trial, ALL, FULL, ORIGINAL,
};

const REQUESTS: usize = 32;
const TERNARY: usize = 243;

#[derive(Default, Debug, PartialEq, Eq)]
struct Work {
    builds: usize,
    hits: usize,
    calls: usize,
}

#[derive(Default)]
struct Report {
    plain: Work,
    syntax: Work,
    archive: Work,
    verification: usize,
    incomplete: usize,
    cases: usize,
    visits: usize,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct Key {
    mask: u16,
    swapped: bool,
}

impl Work {
    fn build(&mut self, key: Key, syntax: bool) -> Checked<Panel> {
        let panel = bound(key.mask, syntax, key.swapped)?;
        self.builds += 1;
        self.calls += TERNARY * panel.units;
        Ok(panel)
    }
}

// One slot per arm. The graph policy cannot change while the slot lives.
struct Slot<'a> {
    syntax: bool,
    entry: Option<(Key, Panel)>,
    work: &'a mut Work,
}
impl<'a> Slot<'a> {
    fn new(work: &'a mut Work, syntax: bool) -> Self {
        Self {
            syntax,
            entry: None,
            work,
        }
    }
    fn lookup(&mut self, key: Key) -> Checked<(&Panel, bool)> {
        let hit = self.entry.as_ref().is_some_and(|(k, _)| *k == key);
        if hit {
            self.work.hits += 1;
        } else {
            self.entry = Some((key, self.work.build(key, self.syntax)?));
        }
        let (_, panel) = self.entry.as_ref().ok_or("missing cache entry")?;
        Ok((panel, hit))
    }
}

impl Report {
    fn visit(&mut self, key: Key, requests: usize) -> Checked<()> {
        let full = bound(ALL, true, key.swapped)?;
        self.verification += TERNARY * full.units;
        self.visits += 1;
        // A new visit always starts cold, including the second A.
        let mut syntax = Slot::new(&mut self.syntax, true);
        let mut archive = Slot::new(&mut self.archive, false);
        for i in 0..requests {
            let (cached, hit) = syntax.lookup(key)?;
            let (stored, other) = archive.lookup(key)?;
            if hit != other || hit != (i != 0) {
                return Err("unmatched reuse schedule");
            }
            let fresh = self.plain.build(key, true)?;
            let seen = cut(4096 + i as u64);
            let y = if i < 9 {
                majority(i)
            } else {
                teacher((i * 17) % 81)
            };
            let obs = Observations {
                seen,
                yes: y & seen,
            };
            let exact = obs.fit(&full.columns, FULL);
            let consensus = vote(&full.columns, exact);
            let outside = obs.fit(&full.columns, FULL & !fresh.ids);
            let local = obs.fit(&fresh.columns, fresh.ids);
            for panel in [&fresh, cached, stored] {
                if panel.ids != fresh.ids
                    || panel.columns != fresh.columns
                    || panel.ids.count_ones() != 18
                {
                    return Err("stale panel");
                }
                let fits = obs.fit(&panel.columns, panel.ids);
                if fits != local
                    || fits | outside != exact
                    || vote(&full.columns, fits | outside) != consensus
                {
                    return Err("reuse changed survivors or vote");
                }
            }
            self.cases += 1;
            self.incomplete += usize::from(local != exact);
        }
        Ok(())
    }
}

fn census(requests: usize) -> Checked<Report> {
    if !(1..=REQUESTS).contains(&requests) {
        return Err("invalid reuse budget");
    }
    let table = audit(ALL, Mode::Expanded, ORIGINAL)?.columns;
    let mut report = Report::default();
    for a in 0..9 {
        for b in a + 1..9 {
            let mut trial = Trial::pair(&table, sources(a, 2), sources(b, 2))?;
            for phase in 0..3 {
                if phase != 0 {
                    trial.cycle(&table, |m| {
                        if m == 0 {
                            Ok(())
                        } else {
                            Err("active during sleep")
                        }
                    })?;
                }
                if trial.mask() != (1 << a) | (1 << b)
                    || trial.bytes() != if phase == 0 { 117 } else { 139 }
                {
                    return Err("unexpected bank on restore");
                }
                report.visit(
                    Key {
                        mask: trial.mask(),
                        swapped: phase == 1,
                    },
                    requests,
                )?;
            }
        }
    }
    Ok(report)
}

// The cost model follows Image::verify -> Bank::health. Count the live
// and prior graphs on every reload, including intermediate dormant images.
fn overhead() -> usize {
    let health = |entries: usize, active: usize| 14 * entries + (81 - 4 * active);
    let initial = health(2, 2) + health(1, 1);
    let cycle: usize = [2, 1, 0, 1, 2]
        .windows(2)
        .map(|w| health(2, w[0]) + health(2, w[1]))
        .sum();
    81 * 81 + 36 * 81 * (initial + 2 * cycle)
}

pub(crate) fn run() -> Checked<()> {
    let r = census(REQUESTS)?;
    println!(
        "arm,requests,builds,hits,local_calls,archive_setup_calls,full_calls,incomplete_local"
    );
    for (name, work, setup) in [
        ("rebuild", &r.plain, 0),
        ("syntax", &r.syntax, 0),
        ("archive", &r.archive, overhead()),
        ("full", &Work::default(), 0),
    ] {
        let incomplete = if name == "full" { 0 } else { r.incomplete };
        println!(
            "{name},{},{},{},{},{setup},{},{incomplete}",
            r.cases, work.builds, work.hits, work.calls, r.verification
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cold_misses_and_one_extra_request() {
        let r = census(2).unwrap();
        assert_eq!(r.visits, 108);
        assert_eq!(
            r.syntax,
            Work {
                builds: 108,
                hits: 108,
                calls: 728271
            }
        );
        assert_eq!(
            r.archive,
            Work {
                builds: 108,
                hits: 108,
                calls: 734832
            }
        );
        assert_eq!(r.plain.calls, 2 * r.syntax.calls);
        assert_eq!(r.verification, 3149280);
        assert_eq!(r.archive.calls + overhead() - r.syntax.calls, 5471874);
        assert!(census(0).is_err());
        assert!(census(REQUESTS + 1).is_err());
    }
    #[test]
    fn single_request_and_key_invalidation() {
        let mut r = Report::default();
        let a = Key {
            mask: (1 << 3) | (1 << 5),
            swapped: false,
        };
        r.visit(a, 1).unwrap();
        assert_eq!(r.plain, r.syntax);
        assert_eq!(r.archive.hits, 0);
        let mut w = Work::default();
        let mut slot = Slot::new(&mut w, false);
        for key in [a, Key { swapped: true, ..a }, a, Key { mask: 3, ..a }, a] {
            let (p, hit) = slot.lookup(key).unwrap();
            assert!(!hit);
            if key.mask == a.mask {
                let obs = Observations {
                    seen: 1 << 27,
                    yes: 1 << 27,
                };
                let ids = obs.fit(&p.columns, (1 << 27) | (1 << 45));
                assert_eq!(ids, 1 << if key.swapped { 27 } else { 45 });
            }
        }
    }
}
