//! Warm search and voting on the same primary observations. No scoring,
//! trace construction, graph builds or development updates inside a sample.
use super::{vote, Checked, Index, Observations, Priorities, Vote};
use std::hint::black_box;
use std::time::Instant;

pub(super) type Batch = Vec<(Observations, Priorities)>;
const N: usize = 6;
const NAMES: [&str; N] = ["fixed", "credit", "swapped", "frequency", "rows", "full"];

fn sample(index: &Index, inputs: &Batch, arm: usize, out: &mut [(u128, Vote)]) -> Checked<u128> {
    let t = &index.full.columns;
    let start = Instant::now();
    for (&(obs, priorities), result) in inputs.iter().zip(out.iter_mut()) {
        let ids = match arm {
            4 => index.intersect(obs).ids,
            5 => obs.fit(t, super::FULL),
            _ => index.witness(obs, priorities[arm], |_| {})?.ids,
        };
        *result = (ids, vote(t, ids));
    }
    black_box(out);
    Ok(start.elapsed().as_nanos())
}

pub(super) fn measure(index: &Index, inputs: &Batch) -> Checked<()> {
    if inputs.len() != 36 * 64 * 2 * 27 {
        return Err("incomplete timing batch");
    }
    let mut reference = vec![(0, Vote::default()); inputs.len()];
    let mut output = reference.clone();
    sample(index, inputs, 5, &mut reference)?;
    let mut times = [[0u128; 2 * N]; N];
    for round in 0..=2 * N {
        for j in 0..N {
            // Warm up once, then rotate each engine through every slot in
            // both directions. Check the entire output after every sample.
            let arm = (round + if round > N { N - 1 - j } else { j }) % N;
            let ns = sample(index, inputs, arm, &mut output)?;
            if output != reference {
                return Err("timed result mismatch");
            }
            if round != 0 {
                times[arm][round - 1] = ns
            }
        }
    }
    println!("engine,cases,samples,min_ns,median_ns,max_ns");
    for (name, mut series) in NAMES.into_iter().zip(times) {
        series.sort_unstable();
        let median = series[N - 1].midpoint(series[N]);
        println!(
            "{name},{},{},{},{median},{}",
            inputs.len(),
            series.len(),
            series[0],
            series[2 * N - 1]
        );
    }
    Ok(())
}
