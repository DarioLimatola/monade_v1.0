//! Warm search and paired index rebuilds on primary observations. No scoring,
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
    println!("engine,cases,rebuild_every,samples,min_ns,median_ns,max_ns");
    for (name, mut series) in NAMES.into_iter().zip(times) {
        series.sort_unstable();
        let median = series[N - 1].midpoint(series[N]);
        println!(
            "{name},{},0,{},{},{median},{}",
            inputs.len(),
            series.len(),
            series[0],
            series[2 * N - 1]
        );
    }
    rebuild_pairs(index, inputs, &reference)
}

// Rebuild the row index inside each batch. The common verified Tensor8
// columns, frozen priorities and fixture extraction stay outside the timer.
fn rebuild_pairs(index: &Index, inputs: &Batch, reference: &[(u128, Vote)]) -> Checked<()> {
    const CASES: usize = 4096;
    let mut output = vec![(0, Vote::default()); CASES];
    for size in [1, 2, 4, 8, 16, 32, 64, 256, 1024, CASES] {
        let mut times = [[0u128; 12]; 2];
        for round in 0..=12 {
            for j in 0..2 {
                let arm = (round + j) % 2;
                let start = Instant::now();
                for (batch, dst) in inputs[..CASES]
                    .chunks_exact(size)
                    .zip(output.chunks_exact_mut(size))
                {
                    let full = black_box(index.full);
                    let fresh = if arm == 0 {
                        Some(Index::new(full)?)
                    } else {
                        None
                    };
                    for ((obs, _), result) in batch.iter().zip(dst) {
                        let ids = match &fresh {
                            Some(idx) => idx.intersect(*obs).ids,
                            None => obs.fit(&full.columns, super::FULL),
                        };
                        *result = (ids, vote(&full.columns, ids));
                    }
                }
                black_box(&output);
                let elapsed = start.elapsed().as_nanos();
                if output != reference[..CASES] {
                    return Err("rebuild result mismatch");
                }
                if round > 0 {
                    times[arm][round - 1] = elapsed
                }
            }
        }
        for (engine, mut series) in ["rows", "full"].into_iter().zip(times) {
            series.sort_unstable();
            let median = series[5].midpoint(series[6]);
            println!(
                "{engine},{CASES},{size},12,{},{median},{}",
                series[0], series[11]
            );
        }
    }
    Ok(())
}
