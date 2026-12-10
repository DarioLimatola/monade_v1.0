//! Independent WP5 pilot. Run `cargo run -p monade-core --release --example rrl`.
//! Primary measure: correct of 128 previously unseen bytes per task/seed; no promotion gate.
//! One label per input, two admissible actions. The teacher chooses signal coordinates and polarity.
//! Delay simulates silence between a sampled action and its terminal outcome. Only C uses bandit
//! feedback; B, D, E and F get supervised labels, so differences also reflect supervision.
//! Pass `-- --matched` for fresh seeds and a common fitting ceiling of 24,576 forward
//! terms (the exhaustive native search cost). One term is a gate evaluation or one
//! multiplication of a feature by a weight during forward inference. Fitting includes
//! proposal and validation inference. This partial cost model excludes updates, target
//! comparisons and allocation. It does not equate gate and multiply CPU costs.
use monade_core::atom::Tensor8;
use monade_core::mix::mix64;
use std::time::Instant;

const DIM: usize = 9; // eight bipolar input lanes and a bias
const HIDDEN: usize = 8; // experimental cap, not an engine topology
const TRAIN: usize = 96;
const VALID: usize = 32;
const EPOCHS: usize = 12;
const WEIGHT_LIMIT: i16 = 512;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Route {
    Fixed,
    Random,
    Local,
    Trace,
    Perturb,
    Growth,
    Surrogate,
}

const ROUTES: [Route; 7] = [
    Route::Fixed,
    Route::Random,
    Route::Local,
    Route::Trace,
    Route::Perturb,
    Route::Growth,
    Route::Surrogate,
];
type Signal = [i16; DIM];

fn sign(score: i32) -> i16 {
    if score < 0 {
        -1
    } else {
        1
    }
}

fn signal(x: u8) -> Signal {
    std::array::from_fn(|i| if i == 8 || x & (1 << i) != 0 { 1 } else { -1 })
}

fn dot(x: &Signal, w: &Signal) -> i32 {
    x.iter()
        .zip(w)
        .map(|(&a, &b)| i32::from(a) * i32::from(b))
        .sum()
}

fn step(w: &mut i16, delta: i32) {
    *w = (i32::from(*w) + delta).clamp(-i32::from(WEIGHT_LIMIT), i32::from(WEIGHT_LIMIT)) as i16;
}

#[derive(Clone)]
struct Net {
    linear: Signal,
    units: [Signal; HIDDEN],
    output: [i16; HIDDEN],
    count: usize,
}

impl Net {
    fn new(route: Route, seed: u64) -> Self {
        let mut net = Self {
            linear: [0; DIM],
            units: [[0; DIM]; HIDDEN],
            output: [0; HIDDEN],
            count: 0,
        };
        if matches!(route, Route::Surrogate | Route::Perturb) {
            net.count = HIDDEN;
            for (i, u) in net.units.iter_mut().enumerate() {
                for (j, w) in u.iter_mut().enumerate() {
                    *w = if mix64(seed ^ (i * DIM + j) as u64) & 1 == 0 {
                        1
                    } else {
                        -1
                    };
                }
                net.output[i] = if i % 2 == 0 { 1 } else { -1 };
            }
        }
        net
    }

    fn forward(&self, x: &Signal) -> ([i32; HIDDEN], i32) {
        let mut pre = [0; HIDDEN];
        let mut y = dot(x, &self.linear);
        for (i, p) in pre.iter_mut().enumerate().take(self.count) {
            *p = dot(x, &self.units[i]);
            y += i32::from(self.output[i]) * i32::from(sign(*p));
        }
        (pre, y)
    }

    fn local(&mut self, x: &Signal, label: i16, backprop: bool) {
        let (pre, y) = self.forward(x);
        if y * i32::from(label) >= 1 {
            return;
        }
        for (w, &v) in self.linear.iter_mut().zip(x) {
            step(w, i32::from(label * v));
        }
        for (i, &p) in pre.iter().enumerate().take(self.count) {
            // Stored Q3 hidden weights use a straight-through window of one real unit.
            // A one-eighth real update corresponds to one stored integer step.
            let upstream = i32::from(label) * i32::from(self.output[i]);
            if backprop && p.abs() <= 8 {
                for (w, &v) in self.units[i].iter_mut().zip(x) {
                    step(w, upstream * i32::from(v));
                }
            }
            step(&mut self.output[i], i32::from(label * sign(p)));
        }
    }

    fn perturb(&mut self, x: &Signal, label: i16, draw: u64) {
        let index = draw as usize % (HIDDEN * (DIM + 1) + DIM);
        let delta = if draw & (1 << 32) != 0 { 1 } else { -1 };
        let baseline = self.forward(x).1;
        let mut fork = self.clone();
        let param = if index < DIM {
            &mut fork.linear[index]
        } else {
            let (unit, lane) = ((index - DIM) / (DIM + 1), (index - DIM) % (DIM + 1));
            if lane == DIM {
                &mut fork.output[unit]
            } else {
                &mut fork.units[unit][lane]
            }
        };
        step(param, delta);
        let loss = |y: i32| (1 - i32::from(label) * y).max(0);
        if loss(fork.forward(x).1) < loss(baseline) {
            *self = fork;
        }
    }

    fn eligibility(&mut self, x: &Signal, label: i16, draw: u64) {
        // Binary contextual bandit. Outside the explore branch, choose greedily.
        let chosen = if draw & 3 == 0 {
            sign(((draw >> 2) & 1) as i32 * 2 - 1)
        } else {
            sign(self.forward(x).1)
        };
        let mut trace = x.map(|v| v * chosen * 16);
        let delay = 1 + (draw >> 8) % 3;
        for _ in 0..delay {
            for v in &mut trace {
                *v /= 2;
            }
        }
        let reward = if chosen == label { 1 } else { -1 };
        for (w, e) in self.linear.iter_mut().zip(trace) {
            step(w, i32::from(e * reward));
        }
    }
}

fn classify(net: &Net, route: Route, x: u8, seed: u64) -> i16 {
    if route == Route::Random {
        sign((mix64(seed ^ u64::from(x)) & 1) as i32 * 2 - 1)
    } else {
        sign(net.forward(&signal(x)).1)
    }
}

// Split by byte identity, without replacement. All 128 test inputs are disjoint from tuning
// and fitting inputs. This tests interpolating a common hidden rule, not transfer to new rules.
fn order(seed: u64) -> [u8; 256] {
    let mut keys = std::array::from_fn(|i| i as u8);
    keys.sort_by_key(|&x| mix64(seed ^ u64::from(x)));
    keys
}

#[derive(Clone, Copy, Debug)]
enum Task {
    Single,
    Pair,
}
struct Teacher {
    a: u8,
    b: u8,
    flip: bool,
    task: Task,
}
impl Teacher {
    fn new(seed: u64, task: Task) -> Self {
        let key = mix64(seed);
        let a = (key % 8) as u8;
        let b = (a + 1 + ((key >> 8) % 7) as u8) % 8;
        Self {
            a,
            b,
            flip: key & (1 << 32) != 0,
            task,
        }
    }
    fn label(&self, x: u8) -> i16 {
        let a = (x >> self.a) & 1;
        let bit = match self.task {
            Task::Single => a,
            Task::Pair => a ^ ((x >> self.b) & 1),
        };
        if (bit != 0) ^ self.flip {
            1
        } else {
            -1
        }
    }
}

type Sample = (u8, i16);
fn hits(net: &Net, samples: &[Sample]) -> usize {
    samples
        .iter()
        .filter(|&&(x, y)| sign(net.forward(&signal(x)).1) == y)
        .count()
}

fn grow(net: &mut Net, train: &[Sample], val: &[Sample], seed: u64) {
    if net.count == HIDDEN {
        return;
    }
    let mut candidate = net.clone();
    let i = candidate.count;
    candidate.count += 1;
    // Propose a sparse threshold feature on two distinct lanes, chosen without labels.
    let a = (seed % 8) as usize;
    let b = (a + 1 + ((seed >> 8) % 7) as usize) % 8;
    candidate.units[i][a] = if seed & 256 == 0 { 1 } else { -1 };
    candidate.units[i][b] = if seed & 512 == 0 { 1 } else { -1 };
    candidate.units[i][8] = -1;
    // Train only the new readout on the residual. Keep the existing representation frozen.
    for &(x, y) in train {
        let (pre, score) = candidate.forward(&signal(x));
        if score * i32::from(y) <= 0 {
            step(&mut candidate.output[i], i32::from(y * sign(pre[i])));
        }
    }
    // A structural proposal must pay one extra validation error per added unit.
    if hits(&candidate, val) > hits(net, val) + 1 {
        *net = candidate;
    }
}

fn forward_terms(hidden: usize) -> usize {
    DIM + hidden * (DIM + 1)
}

#[derive(Default)]
struct FitCost {
    forward_terms: usize,
    presentations: usize,
    validation_reads: usize,
}

fn fit(
    route: Route,
    train: &[Sample],
    validation: &[Sample],
    seed: u64,
    budget: usize,
) -> (Net, FitCost) {
    let mut net = Net::new(route, seed);
    let mut cost = FitCost::default();
    if matches!(route, Route::Fixed | Route::Random) {
        return (net, cost);
    }
    for epoch in 0..EPOCHS {
        for (i, &(x, label)) in train.iter().enumerate() {
            let features = signal(x);
            let draw = mix64(seed ^ (epoch * TRAIN + i) as u64);
            let passes = match route {
                Route::Perturb => 2,
                Route::Trace if draw & 3 == 0 => 0,
                _ => 1,
            };
            let terms = passes * forward_terms(net.count);
            if terms > budget - cost.forward_terms {
                return (net, cost);
            }
            cost.forward_terms += terms;
            cost.presentations += 1;
            match route {
                Route::Fixed | Route::Random => (),
                Route::Local | Route::Growth => net.local(&features, label, false),
                Route::Surrogate => net.local(&features, label, true),
                Route::Trace => net.eligibility(&features, label, draw),
                Route::Perturb => net.perturb(&features, label, draw),
            }
        }
        if route == Route::Growth && net.count < HIDDEN {
            let parent_cost = forward_terms(net.count);
            let candidate_cost = forward_terms(net.count + 1);
            let terms =
                train.len() * candidate_cost + validation.len() * (parent_cost + candidate_cost);
            if terms > budget - cost.forward_terms {
                continue;
            }
            cost.forward_terms += terms;
            cost.presentations += train.len();
            cost.validation_reads += 2 * validation.len();
            grow(&mut net, train, validation, mix64(seed ^ epoch as u64));
        }
    }
    (net, cost)
}

/// Exhaustive bounded search over a single native gate, output lane and readout sign.
/// All eight lanes in a tensor share one candidate byte during scoring. Across the
/// 32 candidate tensors this evaluates all 256 ways to choose a gate and own lane.
/// Selecting on training only keeps validation and evaluation labels private.
#[derive(Clone, Copy)]
struct GateReadout {
    tensor: Tensor8,
    lane: usize,
    polarity: i16,
}

impl GateReadout {
    fn fit(train: &[Sample]) -> Self {
        let mut winner = None;
        for byte in 0..32 {
            let tensor = Tensor8::from_bytes([byte; 8]).expect("legal atom");
            let mut positive_hits = [0; 8];
            for &(input, label) in train {
                let outputs = tensor.step(input);
                for (lane, hits) in positive_hits.iter_mut().enumerate() {
                    let predicted = if outputs & (1 << lane) != 0 { 1 } else { -1 };
                    *hits += usize::from(predicted == label);
                }
            }
            for (lane, hits) in positive_hits.into_iter().enumerate() {
                let inverted = train.len() - hits;
                let polarity = if inverted > hits { -1 } else { 1 };
                let correct = hits.max(inverted);
                if winner.as_ref().is_none_or(|(best, _)| correct > *best) {
                    winner = Some((
                        correct,
                        Self {
                            tensor,
                            lane,
                            polarity,
                        },
                    ));
                }
            }
        }
        winner.expect("nonempty gate space").1
    }

    fn predict(&self, x: u8) -> i16 {
        let enabled = self.tensor.step(x) & (1 << self.lane) != 0;
        if enabled {
            self.polarity
        } else {
            -self.polarity
        }
    }
}

fn main() {
    let matched = match std::env::args().skip(1).collect::<Vec<_>>().as_slice() {
        [] => false,
        [flag] if flag == "--matched" => true,
        _ => {
            eprintln!("usage: rrl [--matched]");
            std::process::exit(2);
        }
    };
    let gate_terms = 32 * 8 * TRAIN;
    let budget = if matched { gate_terms } else { usize::MAX };
    let seeds = if matched { 8..16 } else { 0..8 };
    println!("task,seed,route,train_unique,validation_unique,test_unique,correct,hidden_units,model_bytes,elapsed_us,fit_forward_terms,train_presentations,validation_reads");
    for task in [Task::Single, Task::Pair] {
        for seed in seeds.clone() {
            let teacher = Teacher::new(mix64(seed ^ 0x5445_4143_4845_5200), task);
            let keys = order(mix64(seed ^ 0x53504c4954));
            let (train, rest) = keys.split_at(TRAIN);
            let (validation, test) = rest.split_at(VALID);
            let labeled = |keys: &[u8]| {
                keys.iter()
                    .map(|&x| (x, teacher.label(x)))
                    .collect::<Vec<_>>()
            };
            let train = labeled(train);
            let validation = labeled(validation);
            let start = Instant::now();
            let gate = GateReadout::fit(&train);
            let correct = test
                .iter()
                .filter(|&&x| gate.predict(x) == teacher.label(x))
                .count();
            println!(
                "{task:?},{seed},GateSearch,{TRAIN},0,{},{correct},0,{},{},{gate_terms},{},0",
                test.len(),
                std::mem::size_of::<GateReadout>(),
                start.elapsed().as_micros(),
                32 * TRAIN
            );
            for route in ROUTES {
                let t = Instant::now();
                let learner_seed = mix64(seed ^ 0x4c45_4152_4e45_5200);
                let (net, cost) = fit(route, &train, &validation, learner_seed, budget);
                let correct = test
                    .iter()
                    .filter(|&&x| classify(&net, route, x, learner_seed) == teacher.label(x))
                    .count();
                println!(
                    "{task:?},{seed},{route:?},{},{},{},{correct},{},{},{},{},{},{}",
                    if matches!(route, Route::Fixed | Route::Random) {
                        0
                    } else {
                        TRAIN
                    },
                    if cost.validation_reads > 0 { VALID } else { 0 },
                    test.len(),
                    net.count,
                    std::mem::size_of::<Net>(),
                    t.elapsed().as_micros(),
                    cost.forward_terms,
                    cost.presentations,
                    cost.validation_reads
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_gate_search_fits_each_single_gate_and_readout_polarity() {
        let keys: Vec<u8> = (0..=255).collect();
        for byte in 0..32 {
            let target = Tensor8::from_bytes([byte; 8]).unwrap();
            for polarity in [-1, 1] {
                let labels: Vec<Sample> = keys
                    .iter()
                    .map(|&x| {
                        let y = if target.step(x) & 16 != 0 { 1 } else { -1 };
                        (x, y * polarity)
                    })
                    .collect();
                let learned = GateReadout::fit(&labels);
                assert!(labels.iter().all(|&(x, y)| learned.predict(x) == y));
            }
        }
    }

    #[test]
    fn fitting_cap_covers_proposal_and_validation_passes() {
        let train = [(0, -1), (255, 1)];
        for route in ROUTES {
            for budget in [0, 1, 8, 9, 18, 123, 241, 4000] {
                let (_, cost) = fit(route, &train, &train, 9, budget);
                assert!(cost.forward_terms <= budget, "{route:?}");
            }
        }
        let (_, cost) = fit(Route::Local, &train, &[], 9, 18);
        assert_eq!((cost.forward_terms, cost.presentations), (18, 2));
    }

    #[test]
    fn splits_are_disjoint_and_complete() {
        for seed in 0..8 {
            let mut keys = order(seed);
            keys.sort_unstable();
            assert!(keys.iter().enumerate().all(|(i, &x)| usize::from(x) == i));
        }
    }
    #[test]
    fn saturation_and_delay_boundaries() {
        let mut w = 511;
        step(&mut w, 32);
        assert_eq!(w, 512);
        step(&mut w, -2048);
        assert_eq!(w, -512);
        let mut n = Net::new(Route::Trace, 0);
        n.eligibility(&signal(0), 1, 0);
        assert!(n.linear.iter().any(|w| w.abs() == 8));
    }
    #[test]
    fn rejected_growth_rolls_back() {
        let mut n = Net::new(Route::Growth, 0);
        let before = n.forward(&signal(0));
        grow(&mut n, &[(0, -1)], &[], 7);
        assert_eq!(n.count, 0);
        assert_eq!(n.forward(&signal(0)), before);
    }
}
