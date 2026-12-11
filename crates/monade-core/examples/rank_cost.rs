//! Known-token ranking diagnostic. Run in release mode. Vocabulary sizes and
//! prompt order are fixed so an archived engine can use the same driver.
use monade_core::mind::Mind;
use std::fmt::Write;
use std::hint::black_box;
use std::time::Instant;

fn main() {
    println!("words,mixer,queries,total_us,rank_digest");
    for words in [128, 1024, 4096] {
        let mut corpus = String::new();
        for token in 0..words {
            write!(&mut corpus, "w{token:06} ").unwrap();
        }
        let mut model = Mind::with_memory(8 << 20);
        model.learn_bulk(&corpus);
        let prompts: Vec<_> = (0..8).map(|i| format!("w{:06} ", i * words / 8)).collect();
        for mixed in [false, true] {
            model.set_mixer(mixed);
            black_box(model.predict(&prompts[0]));
            let start = Instant::now();
            let results: Vec<_> = prompts
                .iter()
                .map(|p| black_box(model.predict(p)))
                .collect();
            let micros = start.elapsed().as_micros();
            let mut digest = blake3::Hasher::new();
            for ranking in results {
                for candidate in ranking {
                    digest.update(candidate.unit.as_bytes());
                    digest.update(&[0]);
                    digest.update(&candidate.permille.to_le_bytes());
                    digest.update(&candidate.count.to_le_bytes());
                    digest.update(&candidate.order.to_le_bytes());
                }
            }
            println!(
                "{words},{mixed},{},{micros},{}",
                prompts.len(),
                digest.finalize()
            );
        }
    }
}
