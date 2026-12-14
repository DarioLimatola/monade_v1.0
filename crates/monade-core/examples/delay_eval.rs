//! Development-only delayed credit comparison. At each tick a new binary
//! action precedes any arriving reward. All arms observe the same input stream.
//! Run cargo run --locked --release -p monade-core --example delay_eval.
use monade_core::{
    mix::mix64,
    ticks::{adaptive::Readout, Lanes},
};
use std::collections::VecDeque;

const MAX_LAG: usize = 8;
const TRAIN: usize = 96;
const EPOCHS: usize = 4;
const SCALE: i32 = 16;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Route {
    Aligned,
    Trace,
    TraceQ8,
    Newest,
    Blind,
    Frozen,
}

#[derive(Clone, Copy)]
struct Action {
    tick: usize,
    byte: u8,
    positive: bool,
}

#[derive(Default)]
struct Learner {
    model: Readout,
    pending: VecDeque<Action>,
    mistakes: usize,
    visits: usize,
    credited_due: usize,
    clipped_weights: usize,
}

fn predict(model: Readout, byte: u8) -> bool {
    model.predict(Lanes::new(byte, 255)).unwrap()
}

impl Learner {
    fn act(&mut self, tick: usize, byte: u8) {
        assert!(self.pending.len() <= MAX_LAG);
        self.pending.push_back(Action {
            tick,
            byte,
            positive: predict(self.model, byte),
        });
    }

    // One terminal outcome for the oldest pending action. Only a penalty
    // (-1 on error, 0 otherwise) reaches this update. No teacher or label.
    fn resolve(&mut self, route: Route, tick: usize, penalty: bool, draw: u64) {
        let n = self.pending.len();
        assert!(n > 0);
        self.mistakes += usize::from(penalty);
        if penalty && route != Route::Frozen {
            // Sum local action signs times bipolar features in Q4 or Q8. Rebuild
            // over unresolved actions only. Decay each contribution by age
            // before summing, truncating towards zero. No value estimator.
            let mut delta = [0i32; 9];
            let due = self.pending[0].tick;
            let mut include = |a: Action, magnitude: i32| {
                self.visits += 1;
                self.credited_due += usize::from(a.tick == due && magnitude != 0);
                let step = if a.positive { -magnitude } else { magnitude };
                for (i, d) in delta[..8].iter_mut().enumerate() {
                    *d += if a.byte & (1 << i) == 0 { -step } else { step };
                }
                delta[8] += step;
            };
            match route {
                Route::Aligned => include(self.pending[0], SCALE),
                Route::Newest => include(self.pending[n - 1], SCALE),
                Route::Blind => include(self.pending[(draw % n as u64) as usize], SCALE),
                Route::Trace | Route::TraceQ8 => {
                    // With Q4 the causal term vanishes after four ticks.
                    let scale = if route == Route::TraceQ8 { 256 } else { SCALE };
                    for &action in &self.pending {
                        include(action, scale >> (tick - action.tick));
                    }
                }
                Route::Frozen => unreachable!(),
            }
            let old = self.model.weights();
            let weights = std::array::from_fn(|i| {
                let value = i32::from(old[i]) + delta[i];
                let bounded = value.clamp(i16::MIN.into(), i16::MAX.into());
                self.clipped_weights += usize::from(value != bounded);
                bounded as i16
            });
            self.model = Readout::new(weights, self.model.bias().saturating_add(delta[8]));
        }
        self.pending.pop_front();
    }
}

fn fit(route: Route, lag: usize, seed: u64, train: &[(u8, bool)]) -> Learner {
    assert!(lag <= MAX_LAG);
    let mut learner = Learner::default();
    let actions = train.len() * EPOCHS;
    let key = mix64(seed ^ 0x424c_494e_4400);
    for tick in 0..actions + lag {
        if tick < actions {
            learner.act(tick, train[tick % train.len()].0);
        }
        if tick >= lag {
            let due = tick - lag;
            let action = learner.pending.front().unwrap();
            assert_eq!(action.tick, due);
            let penalty = action.positive != train[due % train.len()].1;
            learner.resolve(route, tick, penalty, mix64(key ^ due as u64));
        }
    }
    assert!(learner.pending.is_empty());
    learner
}

fn samples(seed: u64, majority: bool) -> [(u8, bool); 256] {
    let mut bytes: [u8; 256] = std::array::from_fn(|i| i as u8);
    let key = mix64(seed ^ 0x4445_4c41_5900);
    bytes.sort_by_key(|&x| mix64(key ^ u64::from(x)));
    let mask = (if majority { 7u8 } else { 1u8 }).rotate_left((seed % 8) as u32);
    bytes.map(|x| {
        (
            x,
            ((x & mask).count_ones() * 2 > mask.count_ones()) == (seed < 8),
        )
    })
}

fn hits(model: Readout, data: &[(u8, bool)]) -> usize {
    data.iter()
        .filter(|&&(x, y)| predict(model, x) == y)
        .count()
}

fn main() {
    println!("task,seed,lag,route,actions,penalties,visits,credited_due,clipped_weights,valid_correct,held_correct");
    for majority in [false, true] {
        let task = if majority { "Majority" } else { "Single" };
        for seed in 0..16 {
            let data = samples(seed, majority);
            let (train, rest) = data.split_at(TRAIN);
            let (valid, held) = rest.split_at(32);
            for lag in [0, 1, 4, MAX_LAG] {
                for route in [
                    Route::Aligned,
                    Route::Trace,
                    Route::TraceQ8,
                    Route::Newest,
                    Route::Blind,
                    Route::Frozen,
                ] {
                    let result = fit(route, lag, seed, train);
                    println!(
                        "{task},{seed},{lag},{route:?},{},{},{},{},{},{},{}",
                        TRAIN * EPOCHS,
                        result.mistakes,
                        result.visits,
                        result.credited_due,
                        result.clipped_weights,
                        hits(result.model, valid),
                        hits(result.model, held)
                    );
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_lag_matches_independent_online_readout_up_to_scale() {
        let data = samples(10, true);
        let train = &data[..TRAIN];
        let mut online = Readout::default();
        let mut mistakes = 0;
        for _ in 0..EPOCHS {
            for &(x, y) in train {
                mistakes += usize::from(online.learn(Lanes::new(x, 255), Some(y)));
            }
        }
        for route in [Route::Aligned, Route::Newest, Route::Blind, Route::Trace] {
            let result = fit(route, 0, 10, train);
            assert_eq!(
                result.model.weights(),
                online.weights().map(|w| w * SCALE as i16)
            );
            assert_eq!(result.model.bias(), online.bias() * SCALE);
            assert_eq!(result.mistakes, mistakes);
        }
    }

    #[test]
    fn delayed_credit_uses_original_action_and_flushes_even_short_streams() {
        // Four actions were all taken before even the first penalty.
        let result = fit(Route::Aligned, MAX_LAG, 0, &[(1, false)]);
        assert_eq!(result.mistakes, 4);
        assert_eq!(result.model.weights(), [-64, 64, 64, 64, 64, 64, 64, 64]);
        assert_eq!(result.model.bias(), -64);
        let trace = fit(Route::Trace, MAX_LAG, 0, &[(1, false)]);
        assert_eq!(trace.model, Readout::default()); // even newest age >= 5
        assert_eq!(trace.visits, 10);
        assert_eq!(trace.credited_due, 0);
        let fine = fit(Route::TraceQ8, MAX_LAG, 0, &[(1, false)]);
        assert_eq!(fine.credited_due, 4);
        assert_eq!(fine.model.bias(), -(15 + 7 + 3 + 1));
    }

    #[test]
    fn replay_credits_the_selected_action() {
        for (route, draw, weight) in [
            (Route::Aligned, 1, 16),
            (Route::Newest, 0, -16),
            (Route::Blind, 0, 16),
            (Route::Blind, 1, -16),
        ] {
            let mut agent = Learner::default();
            agent.act(0, 0);
            agent.act(1, 255);
            agent.resolve(route, 1, true, draw);
            assert_eq!(agent.model, Readout::new([weight; 8], -16));
            assert_eq!(agent.credited_due, usize::from(weight > 0));
        }
    }

    #[test]
    fn interleaved_attribution_and_saturation() {
        let mut agent = Learner::default();
        agent.act(0, 0);
        agent.act(1, 255);
        agent.resolve(Route::Trace, 1, true, 0);
        assert_eq!(agent.model, Readout::new([-8; 8], -24));
        agent.resolve(Route::Trace, 2, false, 0);
        assert!(agent.pending.is_empty());
        assert_eq!(agent.model, Readout::new([-8; 8], -24));
        agent.model = Readout::new([i16::MIN; 8], i32::MAX);
        agent.act(3, 255);
        agent.resolve(Route::Aligned, 3, true, 0);
        assert_eq!(agent.clipped_weights, 8);
        assert_eq!(agent.model, Readout::new([i16::MIN; 8], i32::MAX - SCALE));
    }

    #[test]
    fn disjoint_samples_and_no_update_on_frozen_arm() {
        for seed in 0..16 {
            let data = samples(seed, true);
            let mut bytes = data.map(|(x, _)| x);
            bytes.sort_unstable();
            assert_eq!(bytes, std::array::from_fn(|i| i as u8));
            let result = fit(Route::Frozen, MAX_LAG, seed, &data[..TRAIN]);
            assert_eq!(result.model, Readout::default());
            assert_eq!(result.visits, 0);
        }
    }
}
