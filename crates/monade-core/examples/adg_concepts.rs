//! ADG-0 diagnostic on occupied centres of the existing learned concept hierarchy.
//! Run `cargo run --release -p monade-core --example adg_concepts -- TRAIN.txt`.
//! A centre is a 512-bit payload. Its key is the pair (depth, low-order octal prefix).
//! These keys describe one organization and do not provide stable cross-training identities.
use monade_core::concepts::{organize, prefix, Tree, DEPTH, NONE};
use monade_core::signature::{is_word, Counts, Dictionary, Learner, Settings};
use monade_core::{space::Space, word::Block};
use std::collections::{BTreeMap, BTreeSet};
use std::io::{self, Read};

/// Only occupied prefixes: zero-filled slots of an incomplete split are not observations.
fn centres(tree: &Tree, addresses: &[u16], depth: u32) -> BTreeMap<u16, Block> {
    let occupied: BTreeSet<_> = addresses
        .iter()
        .copied()
        .filter(|a| *a != NONE)
        .map(|a| prefix(a, depth))
        .collect();
    occupied
        .into_iter()
        .map(|a| (a, tree.centre(a, depth).expect("occupied centre")))
        .collect()
}

#[derive(Default, Debug)]
struct Summary {
    edges: usize,
    parent_bits: u64,
    alternatives: usize,
    alternative_true_bits: u64,
    alternative_bits: u64,
    best_bits: u64,
    selector_bits: u64,
}

fn compare(parents: &BTreeMap<u16, Block>, children: &BTreeMap<u16, Block>, depth: u32) -> Summary {
    let mut result = Summary::default();
    for (&addr, child) in children {
        let parent_key = prefix(addr, depth - 1);
        let parent = &parents[&parent_key];
        let delta = child.xor(parent);
        assert_eq!(parent.xor(&delta), *child);
        let true_bits = delta.popcount();
        result.edges += 1;
        result.parent_bits += true_bits;

        // Candidate references are occupied centres at the previous depth within the
        // grandparent split. Every candidate is already available in breadth-first order.
        let family = prefix(parent_key, depth - 2);
        let mut choices = Vec::with_capacity(8);
        for digit in 0..8 {
            let key = family | (digit << (3 * (depth - 2)));
            if let Some(centre) = parents.get(&key) {
                choices.push((key, child.hamming(centre)));
            }
        }
        let parent_at = choices.iter().position(|&(k, _)| k == parent_key).unwrap();
        if choices.len() > 1 {
            result.alternatives += 1;
            result.alternative_bits += choices[(parent_at + 1) % choices.len()].1;
            result.alternative_true_bits += true_bits;
        }
        result.best_bits += choices.iter().map(|&(_, d)| d).min().unwrap();
        result.selector_bits += u64::from(choices.len().next_power_of_two().ilog2());
    }
    result
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args_os()
        .nth(1)
        .ok_or("supply a UTF-8 training text")?;
    const MAX_BYTES: u64 = 8 << 20;
    let mut text = String::new();
    std::fs::File::open(path)?
        .take(MAX_BYTES + 1)
        .read_to_string(&mut text)?;
    if text.len() as u64 > MAX_BYTES {
        return Err(io::Error::other("training input exceeds 8 MiB").into());
    }
    let settings = Settings {
        top: 4096,
        center: true,
        ..Default::default()
    };
    let mut counts = Counts::default();
    counts.add_text(&text, settings.keep);
    let mut learner = Learner::new(
        Dictionary::top(&counts, settings.top),
        &Space::genesis(),
        settings,
    )?;
    learner.learn(&text);
    let dict = learner.dictionary();
    let members: Vec<_> = (0..dict.len() as u32)
        .filter(|&id| is_word(dict.unit(id)))
        .collect();
    if members.is_empty() {
        return Err("training text contains no word members".into());
    }
    let (addresses, tree) = organize(
        &learner.signatures(),
        &members,
        DEPTH,
        &Tree::default(),
        &[],
    );
    let mut previous = centres(&tree, &addresses, 1);
    println!(
        "input_bytes={} blake3={} words={} depth1_raw_centres={} centre_bytes=64",
        text.len(),
        blake3::hash(text.as_bytes()),
        members.len(),
        previous.len()
    );
    println!("depth,occupied,parent_changed_bits,alternative_edges,parent_bits_on_alternatives,rotated_parent_bits,best_changed_bits,selector_bits");
    for depth in 2..=DEPTH {
        let nodes = centres(&tree, &addresses, depth);
        let s = compare(&previous, &nodes, depth);
        println!(
            "{depth},{},{},{},{},{},{},{}",
            s.edges,
            s.parent_bits,
            s.alternatives,
            s.alternative_true_bits,
            s.alternative_bits,
            s.best_bits,
            s.selector_bits
        );
        previous = nodes;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use monade_core::word::Word;
    #[test]
    fn exact_parent_is_the_low_prefix_and_only_occupied_peers_compete() {
        let zero = Block::ZERO;
        let one = Block([Word::new(u64::MAX); 8]);
        let parents = BTreeMap::from([(0o20, zero), (0o70, one), (0o11, one)]);
        let children = BTreeMap::from([(0o320, one), (0o470, one), (0o611, zero)]);
        let s = compare(&parents, &children, 3);
        assert_eq!((s.edges, s.parent_bits), (3, 1024));
        assert_eq!(
            (s.alternatives, s.alternative_true_bits, s.alternative_bits),
            (2, 512, 512)
        );
        assert_eq!((s.best_bits, s.selector_bits), (512, 2));
    }
}
