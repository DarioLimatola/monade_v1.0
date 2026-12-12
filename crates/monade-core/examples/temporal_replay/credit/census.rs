//! Finite sensitivity diagnostic for the supplied graph. The complement
//! is used only after selection. Tied alternatives are never promoted.
use super::*;

struct Table([[Score; 32]; 8]);

impl Table {
    fn build(trial: Trial) -> Self {
        assert!(!trial.masked);
        let mut cost = Cost::default();
        let table = std::array::from_fn(|abc| {
            fit(
                Arm::Aligned,
                trial.seed,
                trial.samples(&[abc as u8]),
                &mut cost,
            )
            .scores
        });
        assert_eq!(cost.restores, 8 * GROUP_SIZE * 32);
        Self(table)
    }

    fn scores(&self, groups: u8) -> [Score; 32] {
        let mut scores = [Score::default(); 32];
        for (i, row) in self.0.iter().enumerate() {
            if groups & (1 << i) != 0 {
                for (acc, &part) in scores.iter_mut().zip(row) {
                    *acc = acc.plus(part);
                }
            }
        }
        scores
    }

    fn diagnose(&self, mask: u8) -> Row {
        assert_eq!(mask.count_ones(), 4);
        let trained = choose(Arm::Aligned, 0, self.scores(mask), 0);
        let gate = trained.choice.byte() as usize;
        let best = trained.scores[gate].hits;
        let held = self.scores(!mask);
        let mut low = held[gate].hits;
        let mut high = low;
        for (train, test) in trained.scores.iter().zip(held) {
            if train.hits == best {
                low = low.min(test.hits);
                high = high.max(test.hits);
            }
        }
        Row {
            gate,
            best,
            ties: trained.ties,
            low,
            high,
            selected: held[gate].hits,
            frozen: held[ORIGINAL].hits,
            projection: held[16].hits,
            total: held[gate].total,
        }
    }
}

struct Row {
    gate: usize,
    best: usize,
    ties: usize,
    low: usize,
    high: usize,
    selected: usize,
    frozen: usize,
    projection: usize,
    total: usize,
}

fn partitions() -> impl Iterator<Item = u8> {
    (0..=u8::MAX).filter(|x| x.count_ones() == 4)
}

pub(in super::super) fn run() {
    println!("task,signal_lane,train_mask,gate,train_hits,ties,held_hits,held_frozen,held_projection,held_total,tied_min,tied_max");
    for task in [Task::Parity, Task::Majority] {
        for seed in 0..6 {
            let trial = Trial {
                task,
                seed,
                masked: false,
            };
            let table = Table::build(trial);
            for mask in partitions() {
                let row = table.diagnose(mask);
                println!(
                    "{task:?},{},{mask},{},{},{},{},{},{},{},{},{}",
                    trial.signal(),
                    row.gate,
                    row.best,
                    row.ties,
                    row.selected,
                    row.frozen,
                    row.projection,
                    row.total,
                    row.low,
                    row.high
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cached_scores_match_direct_replay_and_complement() {
        let trial = Trial {
            task: Task::Majority,
            seed: 5,
            masked: false,
        };
        let table = Table::build(trial);
        let keys = groups(5);
        let mask = keys[..4].iter().fold(0u8, |bits, &i| bits | (1 << i));
        let direct = fit(
            Arm::Aligned,
            trial.seed,
            trial.samples(&keys[..4]),
            &mut Cost::default(),
        );
        assert_eq!(direct.scores, table.scores(mask));
        let held = evaluate(
            Arm::Aligned,
            direct.choice,
            &trial.samples(&keys[4..]),
            &mut Cost::default(),
        );
        assert_eq!(held, table.scores(!mask)[direct.choice.byte() as usize]);
    }

    #[test]
    fn census_matches_independent_truth_table_counts() {
        assert_eq!(partitions().count(), 70);
        for task in [Task::Parity, Task::Majority] {
            for seed in 0..6 {
                let trial = Trial {
                    task,
                    seed,
                    masked: false,
                };
                let table = Table::build(trial);
                let full = table.scores(255);
                let max = full.iter().map(|s| s.hits).max().unwrap();
                let winners: Vec<_> = full
                    .iter()
                    .enumerate()
                    .filter(|(_, s)| s.hits == max)
                    .map(|(i, _)| i)
                    .collect();
                let j = usize::from(trial.signal());
                let tied = partitions().filter(|&m| table.diagnose(m).ties > 1).count();
                assert_eq!(full[ORIGINAL].hits, 4 * GROUP_SIZE);
                match task {
                    Task::Parity => {
                        assert_eq!(max, 8 * GROUP_SIZE);
                        assert_eq!(winners, [16 + j]);
                        assert_eq!(tied, 21);
                    }
                    Task::Majority => {
                        assert_eq!(max, 6 * GROUP_SIZE);
                        assert_eq!(winners, [j, 16, 17]);
                        assert_eq!(tied, 37);
                    }
                }
            }
        }
    }
}
