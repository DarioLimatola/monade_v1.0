//! Ordering may change the work, never the meaning of an exact fit.
//! A mismatch on one observed row rejects every ID disagreeing there.
use super::{
    census::{observe, outer_xor},
    *,
};

struct Index<'a> {
    full: &'a Panel,
    positive: [u128; 32],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Scan {
    ids: u128,
    probes: u8,
    intersections: u8,
}

impl<'a> Index<'a> {
    fn new(full: &'a Panel) -> Checked<Self> {
        if full.ids != FULL {
            return Err("sparse order table");
        }
        Self::for_panel(full)
    }

    fn for_panel(full: &'a Panel) -> Checked<Self> {
        if full.ids == 0 || full.ids & !FULL != 0 {
            return Err("invalid index panel");
        }
        let positive = std::array::from_fn(|r| {
            full.ids
                & full
                    .columns
                    .iter()
                    .enumerate()
                    .fold(0, |mask, (i, col)| mask | (u128::from(col >> r & 1) << i))
        });
        Ok(Self { full, positive })
    }

    fn agreeing(&self, obs: Observations, r: u32) -> u128 {
        let yes = self.positive[r as usize];
        if obs.yes >> r & 1 != 0 {
            yes
        } else {
            self.full.ids & !yes
        }
    }

    fn intersect(&self, obs: Observations) -> Scan {
        self.within(obs, self.full.ids)
    }

    fn within(&self, obs: Observations, mut ids: u128) -> Scan {
        let mut rows = obs.seen;
        let mut intersections = 0;
        while rows != 0 && ids != 0 {
            ids &= self.agreeing(obs, rows.trailing_zeros());
            rows &= rows - 1;
            intersections += 1;
        }
        Scan {
            ids,
            probes: 0,
            intersections,
        }
    }

    fn witness(
        &self,
        obs: Observations,
        priority: Choice,
        mut visit: impl FnMut(u8),
    ) -> Checked<Scan> {
        if obs.yes & !obs.seen != 0 || priority.is_some_and(|p| p >= 9) {
            return Err("invalid order input");
        }
        let first = priority.map_or(0, group);
        let mut pending = self.full.ids;
        let mut ids = 0;
        let mut used = 0u32;
        let mut probes = 0;
        while pending != 0 {
            let preferred = pending & first;
            let i = if preferred != 0 { preferred } else { pending }.trailing_zeros();
            let pivot = 1u128 << i;
            visit(i as u8);
            probes += 1;
            let diff = (self.full.columns[i as usize] ^ obs.yes) & obs.seen;
            if diff == 0 {
                ids |= pivot;
                pending ^= pivot;
            } else {
                let row = diff.trailing_zeros();
                let bit = 1 << row;
                pending &= self.agreeing(obs, row);
                if used & bit != 0 || pending & pivot != 0 {
                    return Err("non-progressing witness");
                }
                used |= bit;
            }
        }
        Ok(Scan {
            ids,
            probes,
            intersections: used.count_ones() as u8,
        })
    }

    fn trace(&self, obs: Observations, priority: Choice) -> Checked<Trace> {
        let mut pivots = [0; 81];
        let mut n = 0;
        let scan = self.witness(obs, priority, |i| {
            pivots[n] = i;
            n += 1
        })?;
        Ok(Trace {
            priority,
            scan,
            pivots,
        })
    }
}

// For a fixed observation and table each pivot uniquely determines its
// first conflicting row or a complete fit. Keep the sequence for replay.
#[derive(Debug, PartialEq, Eq)]
struct Trace {
    priority: Choice,
    scan: Scan,
    pivots: [u8; 81],
}

#[path = "order/switching.rs"]
pub(crate) mod switching;
#[path = "order/timing.rs"]
mod timing;

const ARMS: [&str; 4] = ["fixed", "credit", "swapped", "frequency"];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Work {
    probes: u64,
    intersections: u64,
    wins: u64,
    ties: u64,
    losses: u64,
}

impl Work {
    fn add(&mut self, scan: Scan, fixed: Scan) {
        self.probes += u64::from(scan.probes);
        self.intersections += u64::from(scan.intersections);
        self.wins += u64::from(scan.probes < fixed.probes);
        self.ties += u64::from(scan.probes == fixed.probes);
        self.losses += u64::from(scan.probes > fixed.probes);
    }
}

#[derive(Default)]
struct Report {
    cases: u64,
    empty: u64,
    survivors: u64,
    direct: u64,
    scores: Score,
    arms: [Work; 4],
}

impl Report {
    fn print(&self, protocol: &str, source: &str, opposite: bool) {
        for (arm, w) in ARMS.into_iter().zip(self.arms) {
            println!(
                "{protocol},{source},{opposite},{arm},{},{},{},{},{},{},{},{},{},{},{},{}",
                self.cases,
                self.empty,
                self.survivors,
                w.probes,
                w.intersections,
                self.direct,
                w.wins,
                w.ties,
                w.losses,
                self.scores.correct,
                self.scores.wrong,
                self.scores.abstain
            );
        }
    }

    fn audit(
        &mut self,
        index: &Index,
        obs: Observations,
        y: u32,
        traces: &[Trace; 4],
    ) -> Checked<()> {
        let cols = &index.full.columns;
        let ids = obs.fit(cols, FULL);
        let reference = vote(cols, ids);
        let direct = index.intersect(obs);
        if direct.ids != ids {
            return Err("intersection disagreement");
        }
        for (work, t) in self.arms.iter_mut().zip(traces) {
            let scan = t.scan;
            if scan.ids != ids
                || vote(cols, scan.ids) != reference
                || u32::from(scan.probes) != ids.count_ones() + u32::from(scan.intersections)
                || scan.intersections > direct.intersections
            {
                return Err("order parity or bound");
            }
            work.add(scan, traces[0].scan);
        }
        self.cases += 1;
        self.empty += u64::from(ids == 0);
        self.survivors += u64::from(ids.count_ones());
        self.direct += u64::from(direct.intersections);
        self.scores.add(reference, obs.seen, y);
        Ok(())
    }
}

type Priorities = [Choice; 4];

struct World {
    log: Journal,
    credits: [Credit; 2],
    trace_a: Vec<Trace>,
    crossed: [[Work; 2]; 2],
}
impl World {
    fn priorities(&self, keys: [usize; 2], c: usize, active: u16) -> Priorities {
        [
            None,
            unique(keys, self.credits[c].points),
            unique(keys, self.credits[1 - c].points),
            unique(keys, self.credits[c].counts),
        ]
        .map(|choice| choice.filter(|p| active >> p & 1 != 0))
    }
}

// One physical bank services all 64 worlds. No world carries development
// credit into another world. Both contexts are frozen before the first A.
fn run_bank(
    exp: &Experiment,
    table: &super::super::super::Columns,
    trial: &mut Trial,
    protocol: Protocol,
    reports: &mut [[Report; 2]; 2],
    index: &Index,
    mut batch: Option<&mut timing::Batch>,
) -> Checked<()> {
    let targets = if protocol == Protocol::Primary { 27 } else { 9 };
    let mut worlds = Vec::with_capacity(64);
    for w in 0..64 {
        let log = Journal::generate(exp.keys, w, protocol);
        let credits = Journal::restore(log.bytes(), exp, w, protocol)?;
        worlds.push(World {
            log,
            credits,
            trace_a: Vec::with_capacity(targets + 9),
            crossed: Default::default(),
        });
    }
    for phase in 0..3 {
        let c = phase % 2;
        if phase > 0 {
            trial.cycle(table, |mask| {
                for world in &worlds {
                    if world.priorities(exp.keys, c, mask) != [None; 4] {
                        return Err("dormant priority");
                    }
                }
                Ok(())
            })?;
        }
        for (w, world) in worlds.iter_mut().enumerate() {
            if phase == 2 {
                let rebuilt = Journal::restore(world.log.bytes(), exp, w, protocol)?;
                if rebuilt != world.credits {
                    return Err("order replay changed credit");
                }
                world.credits = rebuilt;
            }
            let priorities = world.priorities(exp.keys, c, trial.mask());
            for (opposite, split) in reports.iter_mut().enumerate() {
                if phase == 2 && opposite == 1 {
                    continue;
                }
                let seen = cut((4096 + 2 * w + (c ^ opposite)) as u64);
                for i in 0..targets + 9 {
                    let outside = i >= targets;
                    let y = if outside {
                        majority(i - targets)
                    } else if targets == 9 {
                        outer_xor(i, 2)
                    } else {
                        outer_xor(i / 3, i % 3)
                    };
                    let obs = observe(seen, y);
                    if phase < 2 && opposite == 0 && !outside {
                        if let Some(inputs) = batch.as_mut() {
                            inputs.push((obs, priorities))
                        }
                    }
                    let learned = index.trace(obs, priorities[1])?;
                    if phase == 2 {
                        if world.trace_a.get(i) != Some(&learned) {
                            return Err("changed ordering on A replay");
                        }
                        continue;
                    }
                    let traces = [
                        index.trace(obs, None)?,
                        learned,
                        index.trace(obs, priorities[2])?,
                        index.trace(obs, priorities[3])?,
                    ];
                    let source = usize::from(outside);
                    split[source].audit(index, obs, y, &traces)?;
                    for (work, trace) in world.crossed[source].iter_mut().zip(&traces[1..3]) {
                        work.add(trace.scan, traces[0].scan);
                    }
                    if phase == 0 && opposite == 0 {
                        let [_, credit, _, _] = traces;
                        world.trace_a.push(credit);
                    }
                }
            }
            if phase == 1 && world.crossed.iter().any(|pair| pair[0] != pair[1]) {
                return Err("crossed order imbalance");
            }
        }
    }
    Ok(())
}

pub(crate) fn run(benchmark: bool) -> Checked<()> {
    let setup = std::time::Instant::now();
    let full = build(ALL, true)?;
    let index = Index::new(&full)?;
    let table = audit(ALL, Mode::Expanded, ORIGINAL)?.columns;
    if !benchmark {
        println!("protocol,source,opposite_cut,arm,cases,empty,survivors,probes,witnesses,direct_rows,wins,ties,losses,correct,wrong,abstain");
    }
    for (name, protocol) in [("primary", Protocol::Primary), ("novel", Protocol::Novel)] {
        let mut reports = Default::default();
        let mut batch = benchmark.then(|| Vec::with_capacity(36 * 64 * 2 * 27));
        for a in 0..9 {
            for b in a + 1..9 {
                let mut trial = Trial::pair(&table, sources(a, 2), sources(b, 2))?;
                let exp = Experiment {
                    keys: [a, b],
                    full: &full,
                    bank: build(trial.mask(), false)?,
                    syntax: build((1 << a) | (1 << b), true)?,
                };
                run_bank(
                    &exp,
                    &table,
                    &mut trial,
                    protocol,
                    &mut reports,
                    &index,
                    batch.as_mut(),
                )?;
            }
        }
        if let Some(inputs) = batch {
            eprintln!(
                "primary audit and setup including replay {} us",
                setup.elapsed().as_micros()
            );
            return timing::measure(&index, &inputs);
        }
        for (opposite, [held, stress]) in reports.iter().enumerate() {
            held.print(name, "held", opposite == 1);
            stress.print(name, "majority", opposite == 1);
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "order/tests.rs"]
mod tests;
