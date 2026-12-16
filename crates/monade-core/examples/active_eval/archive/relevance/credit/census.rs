use super::*;

const ARMS: [&str; 4] = ["full", "credit", "swapped", "frequency"];
const SPLITS: [&str; 6] = [
    "preferred",
    "rival",
    "outside",
    "uniform",
    "majority",
    "crossed",
];

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
struct Results {
    score: Score,
    hits: u64,
    fallback: u64,
    no_choice: u64,
    extra: u64,
    comparisons: u64,
}

impl Results {
    fn add(
        &mut self,
        obs: Observations,
        y: u32,
        choice: Choice,
        decision: Decision,
        full: Vote,
    ) -> Checked<()> {
        if decision.vote.known & full.known != full.known
            || (decision.vote.yes ^ full.yes) & full.known != 0
        {
            return Err("lost Full vote");
        }
        let (_, errors) = self.score.add(decision.vote, obs.seen, y);
        self.extra += u64::from((errors & !full.known).count_ones());
        if decision.local {
            self.hits += 1
        } else if choice.is_some() {
            self.fallback += 1
        } else {
            self.no_choice += 1
        }
        self.comparisons += if decision.local { 9 } else { 81 };
        Ok(())
    }
    fn value(self) -> i64 {
        self.score.correct as i64 - 4 * self.score.wrong as i64
    }
}

#[derive(Default)]
struct Report {
    results: [[Results; 4]; 6],
    selections: [u32; 4],
    dev_gain: i64,
    replayed: usize,
}

struct World {
    log: Journal,
    credits: [Credit; 2],
    // The full first A trace is retained only for an exact audit comparison.
    first: Vec<Decision>,
    crossed: [Results; 2],
}

impl World {
    fn choices(&self, keys: [usize; 2], c: usize) -> [Choice; 4] {
        [
            None,
            unique(keys, self.credits[c].points),
            unique(keys, self.credits[1 - c].points),
            unique(keys, self.credits[c].counts),
        ]
    }
    fn freeze(
        exp: &Experiment,
        w: usize,
        protocol: Protocol,
        report: &mut Report,
    ) -> Checked<Self> {
        let log = Journal::generate(exp.keys, w, protocol);
        let credits = Journal::restore(log.bytes(), exp, w, protocol)?;
        for (c, credit) in credits.iter().enumerate() {
            let winner = unique(exp.keys, credit.points);
            let best = credit.points[0].max(credit.points[1]);
            let index = match winner {
                Some(p) => {
                    report.dev_gain += i64::from(best);
                    usize::from(p != exp.keys[c ^ (w & 1)])
                }
                None if best > 0 => 3,
                None => 2,
            };
            report.selections[index] += 1;
        }
        Ok(Self {
            log,
            credits,
            first: Vec::with_capacity(36),
            crossed: [Results::default(); 2],
        })
    }
}

// Use a scalar teacher on the held split, independent of the bit-parallel
// training fixture. No student access to the teacher, its ID or the cut index.
pub(super) fn outer_xor(p: usize, k: usize) -> u32 {
    let gate = |n: usize, x: bool, y: bool| match n {
        0 => x && y,
        1 => x || y,
        _ => x != y,
    };
    (0..32).fold(0, |bits, r| {
        let first = gate(p / 3, r & 1 != 0, r & 2 != 0);
        let h = gate(p % 3, first, r & 4 != 0);
        let value = gate(k, h, r & 8 != 0) ^ (r & 16 != 0);
        bits | (u32::from(value) << r)
    })
}

pub(super) fn observe(seen: u32, y: u32) -> Observations {
    Observations {
        seen,
        yes: seen & y,
    }
}

fn run_bank(
    exp: &Experiment,
    table: &super::super::super::Columns,
    trial: &mut Trial,
    protocol: Protocol,
    report: &mut Report,
) -> Checked<()> {
    let mut worlds = (0..64)
        .map(|w| World::freeze(exp, w, protocol, report))
        .collect::<Checked<Vec<_>>>()?;
    let targets = if protocol == Protocol::Primary { 27 } else { 9 };
    for phase in 0..3 {
        let c = phase % 2;
        if phase > 0 {
            trial.cycle(table, |mask| {
                if mask != 0 {
                    return Err("dormant bank active");
                }
                for p in exp.keys {
                    let obs = observe(cut(4096), outer_xor(p, 2));
                    if exp.decide(mask, Some(p), obs)? != exp.decide(mask, None, obs)? {
                        return Err("dormant choice used");
                    }
                }
                Ok(())
            })?;
        }
        let active = trial.mask();
        for (w, world) in worlds.iter_mut().enumerate() {
            if phase == 2 {
                let rebuilt = Journal::restore(world.log.bytes(), exp, w, protocol)?;
                if rebuilt != world.credits {
                    return Err("changed credit");
                }
                world.credits = rebuilt;
            }
            let choices = world.choices(exp.keys, c);
            let seen = cut((4096 + 2 * w + c) as u64);
            let other = cut((4096 + 2 * w + 1 - c) as u64);
            for i in 0..targets + 9 {
                let (p, y) = if i >= targets {
                    (i - targets, majority(i - targets))
                } else if targets == 9 {
                    (i, outer_xor(i, 2))
                } else {
                    (i / 3, outer_xor(i / 3, i % 3))
                };
                let obs = observe(seen, y);
                let learned = exp.decide(active, choices[1], obs)?;
                if phase == 2 {
                    if world.first.get(i) != Some(&learned) {
                        return Err("changed A decision");
                    }
                    report.replayed += 1;
                    continue;
                }
                if phase == 0 {
                    world.first.push(learned)
                }
                let split = if i >= targets {
                    4
                } else if p == exp.keys[c ^ (w & 1)] {
                    0
                } else if p == exp.keys[1 ^ c ^ (w & 1)] {
                    1
                } else {
                    2
                };
                let baseline = exp.decide(active, None, obs)?;
                let crossed = observe(other, y);
                let other_full = exp.decide(active, None, crossed)?;
                for (j, choice) in choices.into_iter().enumerate() {
                    let d = match j {
                        0 => baseline,
                        1 => learned,
                        _ => exp.decide(active, choice, obs)?,
                    };
                    report.results[split][j].add(obs, y, choice, d, baseline.vote)?;
                    if i >= targets {
                        continue;
                    }
                    report.results[3][j].add(obs, y, choice, d, baseline.vote)?;
                    let swapped_cut = exp.decide(active, choice, crossed)?;
                    for (o, decision, reference) in
                        [(obs, d, baseline), (crossed, swapped_cut, other_full)]
                    {
                        report.results[5][j].add(o, y, choice, decision, reference.vote)?;
                        if j == 1 || j == 2 {
                            world.crossed[j - 1].add(o, y, choice, decision, reference.vote)?;
                        }
                    }
                }
            }
            if phase == 1 && world.crossed[0] != world.crossed[1] {
                return Err("crossed swap imbalance");
            }
        }
    }
    Ok(())
}

fn census() -> Checked<[Report; 2]> {
    let full = build(ALL, true)?;
    let table = audit(ALL, Mode::Expanded, ORIGINAL)?.columns;
    for id in (2..81).step_by(3) {
        if full.columns[id] != outer_xor(id / 9, id / 3 % 3) {
            return Err("scalar oracle disagreement");
        }
    }
    let mut reports = [Report::default(), Report::default()];
    for a in 0..9 {
        for b in a + 1..9 {
            let mut trial = Trial::pair(&table, sources(a, 2), sources(b, 2))?;
            let exp = Experiment {
                keys: [a, b],
                full: &full,
                bank: build(trial.mask(), false)?,
                syntax: build((1 << a) | (1 << b), true)?,
            };
            if exp.bank.ids != exp.syntax.ids
                || exp.bank.columns != exp.syntax.columns
                || exp.bank.units < exp.syntax.units
            {
                return Err("unsupported cost or topology");
            }
            for (protocol, report) in [Protocol::Primary, Protocol::Novel]
                .into_iter()
                .zip(&mut reports)
            {
                run_bank(&exp, &table, &mut trial, protocol, report)?;
            }
        }
    }
    Ok(reports)
}

pub(crate) fn run() -> Checked<()> {
    println!("protocol,split,arm,correct,wrong,abstain,utility,extra_errors,hits,fallback,no_choice,comparisons");
    for (name, report) in ["primary", "novel"].into_iter().zip(census()?) {
        eprintln!(
            "{name} selections={:?} dev_gain={} replayed={}",
            report.selections, report.dev_gain, report.replayed
        );
        for (split, arms) in SPLITS.into_iter().zip(report.results) {
            for (arm, row) in ARMS.into_iter().zip(arms) {
                let Score {
                    correct,
                    wrong,
                    abstain,
                } = row.score;
                println!(
                    "{name},{split},{arm},{correct},{wrong},{abstain},{},{},{},{},{},{}",
                    row.value(),
                    row.extra,
                    row.hits,
                    row.fallback,
                    row.no_choice,
                    row.comparisons
                );
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn held_controls_and_replay_on_one_bank() {
        let full = build(ALL, true).unwrap();
        let table = audit(ALL, Mode::Expanded, ORIGINAL).unwrap().columns;
        let mut trial = Trial::pair(&table, sources(0, 2), sources(1, 2)).unwrap();
        let exp = Experiment {
            keys: [0, 1],
            full: &full,
            bank: build(3, false).unwrap(),
            syntax: build(3, true).unwrap(),
        };
        for (protocol, n) in [(Protocol::Primary, 27), (Protocol::Novel, 9)] {
            let mut r = Report::default();
            run_bank(&exp, &table, &mut trial, protocol, &mut r).unwrap();
            assert_eq!(r.selections.iter().sum::<u32>(), 128);
            assert_eq!(r.replayed, 64 * (n + 9));
            assert_eq!(r.results[5][1], r.results[5][2]);
            assert_eq!(r.results[3][0].score.wrong, 0);
            assert!(r.results[3][1].extra > 0);
            assert_eq!(r.results[3][0].comparisons, 128 * 81 * n as u64);
            for row in r.results[3] {
                assert_eq!(
                    row.score.correct + row.score.wrong + row.score.abstain,
                    128 * 24 * n as u64
                );
            }
        }
    }
}
