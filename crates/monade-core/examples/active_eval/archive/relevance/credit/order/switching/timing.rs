//! Paired samples, identical inputs and output stores. Cold mode also
//! reconstructs and checks each Tensor8 graph, including every A return.
use super::*;
use std::hint::black_box;
use std::time::Instant;

const MAX: usize = 256;
const SAMPLES: usize = 12;

pub(super) struct Visit {
    layout: Layout,
    panel: Panel,
    queries: [Query; MAX],
}

pub(super) fn visits(known: u32, support: u128) -> Checked<Vec<Visit>> {
    PATH.into_iter()
        .map(|layout| {
            let panel = layout.build()?;
            let queries = std::array::from_fn(|i| {
                let seen = match known {
                    0 => 0,
                    1 => 1 << (i % 32),
                    8 => cut(4096 + (i % 128) as u64),
                    32 => u32::MAX,
                    _ => unreachable!(),
                };
                Query {
                    support: support & panel.ids,
                    obs: observe(seen, panel.columns[if i % 2 == 0 { 80 } else { 0 }]),
                }
            });
            Ok(Visit {
                layout,
                panel,
                queries,
            })
        })
        .collect()
}

pub(super) fn sample(
    path: &[Visit],
    rows: bool,
    cold: bool,
    uses: usize,
    out: &mut [ResultBits],
) -> Checked<u128> {
    if path.is_empty()
        || uses == 0
        || !MAX.is_multiple_of(uses)
        || out.len() > MAX * path.len()
        || !out.len().is_multiple_of(path.len() * uses)
    {
        return Err("invalid timing batch");
    }
    let start = Instant::now();
    for (cycle, dst) in out.chunks_exact_mut(path.len() * uses).enumerate() {
        for (v, slot) in path.iter().zip(dst.chunks_exact_mut(uses)) {
            let fresh;
            let panel = if cold {
                fresh = v.layout.build()?;
                &fresh
            } else {
                &v.panel
            };
            let engine = Engine::new(black_box(panel), rows)?;
            for (&q, result) in v.queries[cycle * uses..].iter().zip(slot) {
                *result = engine.answer(q)?;
            }
        }
    }
    black_box(out);
    Ok(start.elapsed().as_nanos())
}

fn paired(path: &[Visit], cold: bool, uses: usize, known: u32, name: &str) -> Checked<()> {
    let mut reference = vec![(0, Vote::default()); MAX * path.len()];
    sample(path, false, false, uses, &mut reference)?;
    let mut output = reference.clone();
    let mut times = [[0u128; SAMPLES]; 2];
    let mut wins = 0;
    for round in 0..=SAMPLES {
        for j in 0..2 {
            let arm = (round + j) % 2;
            let ns = sample(path, arm == 1, cold, uses, &mut output)?;
            if output != reference {
                return Err("timed visit parity");
            }
            if round > 0 {
                times[arm][round - 1] = ns;
            }
        }
        if round > 0 && times[1][round - 1] < times[0][round - 1] {
            wins += 1;
        }
    }
    let [full, rows] = times.map(|mut t| {
        t.sort_unstable();
        t[5].midpoint(t[6])
    });
    let builds = reference.len() / uses;
    println!(
        "{cold},{name},{known},{uses},{},{builds},{full},{rows},{wins}",
        reference.len()
    );
    Ok(())
}

pub(super) fn measure() -> Checked<()> {
    eprintln!(
        "panel_bytes={} borrowed_index_bytes={}",
        size_of::<Panel>(),
        size_of::<Index>()
    );
    println!("cold,support,observed,uses,cases,visits,full_ns,rows_ns,rows_wins_of_12");
    for (name, support) in [
        ("panel", super::super::FULL),
        ("pair", 1 | (1 << 80)),
        ("single", 1 << 80),
    ] {
        for known in [0, 1, 8, 32] {
            let path = visits(known, support)?;
            for uses in [1, 8, 32, MAX] {
                paired(&path, false, uses, known, name)?;
            }
            if name == "panel" && known == 8 {
                paired(&path, true, MAX, known, name)?;
            }
        }
    }
    Ok(())
}
