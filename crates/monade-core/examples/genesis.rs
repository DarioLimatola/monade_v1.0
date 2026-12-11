//! Genesis pilot for the bounded byte-function registry.
//!
//! Run `cargo run -p monade-core --release --example genesis -- SEED NEW_FILE`.
//! The seed chooses two hidden byte transforms. Discovery sees only labelled
//! examples. Independent support selects a function or its call order. Final
//! evaluation covers the entire reserved byte partition. The transfer task
//! uses a supplied coordinate adapter and scores routed octal-coordinate
//! vectors; it measures reuse of the learned mask mapping, not learning of
//! that adapter. Stage counts describe this synthetic family only.

use monade_core::functions::{Example, FunctionId, Library, Value};
use monade_core::{geometry, vector::Address};
use std::fs::File;
use std::io::{Read, Write};
use std::path::Path;

fn hash(seed: u64, domain: u8, counter: u8) -> [u8; 32] {
    let mut hasher = blake3::Hasher::new();
    hasher.update(&seed.to_le_bytes());
    hasher.update(&[domain, counter]);
    *hasher.finalize().as_bytes()
}

/// Disjoint input partitions, independent of labels. Hash ordering avoids
/// privileging a contiguous range in the finite 8-bit domain.
fn partitions(seed: u64) -> [Vec<u8>; 4] {
    let mut inputs: Vec<u8> = (0..=255).collect();
    inputs.sort_by_key(|&x| hash(seed, 0, x));
    [
        inputs[..48].to_vec(),
        inputs[48..80].to_vec(),
        inputs[80..96].to_vec(),
        inputs[96..].to_vec(),
    ]
}

fn examples(inputs: &[u8], target: impl Fn(u8) -> u8) -> Vec<Example> {
    inputs
        .iter()
        .map(|&input| Example {
            input,
            target: target(input),
        })
        .collect()
}

fn run_byte(lib: &Library, id: FunctionId, x: u8) -> Result<u8, &'static str> {
    match lib.apply(id, Value::Byte(x))? {
        Value::Byte(out) => Ok(out),
        _ => Err("expected byte output"),
    }
}

fn score(lib: &Library, id: FunctionId, cases: &[Example]) -> Result<usize, &'static str> {
    let mut correct = 0;
    for case in cases {
        correct += usize::from(run_byte(lib, id, case.input)? == case.target);
    }
    Ok(correct)
}

/// Select using labelled support and reject an ambiguous optimum.
fn choose(
    lib: &Library,
    ids: &[FunctionId],
    support: &[Example],
) -> Result<Option<FunctionId>, &'static str> {
    let mut best = 0;
    let mut winner = None;
    for &id in ids {
        let n = score(lib, id, support)?;
        match n.cmp(&best) {
            std::cmp::Ordering::Greater => {
                best = n;
                winner = Some(id);
            }
            std::cmp::Ordering::Equal => winner = None,
            std::cmp::Ordering::Less => {}
        }
    }
    Ok(winner)
}

/// Independent mask oracle using cyclic indexing rather than the engine's
/// interpreter. Bit i controls coordinate Di. All eight coordinates of the
/// point are nonzero, so route mistakes cannot hide behind zero coordinates.
fn transfer(
    lib: &Library,
    id: FunctionId,
    seed: u64,
    shift: usize,
    domain: u8,
    last_case: u8,
) -> Result<(usize, usize), &'static str> {
    let mut correct = 0;
    let mut identity = 0;
    for case in 0..=last_case {
        let bytes = hash(seed, domain, case);
        let mask = (1u8 << (bytes[8] % 8)) | (1u8 << (bytes[9] % 8));
        let digits = std::array::from_fn(|i| 1 + bytes[i] % 7);
        let point = Address::from_digits(digits).map_err(|_| "invalid generated point")?;
        let expected = std::array::from_fn(|i| {
            if (mask >> ((i + 8 - shift) % 8)) & 1 == 1 {
                digits[i]
            } else {
                0
            }
        });
        let prediction = geometry::project(point, run_byte(lib, id, mask)?);
        correct += usize::from(prediction.digits() == expected);
        identity += usize::from(geometry::project(point, mask).digits() == expected);
    }
    Ok((correct, identity))
}

fn checkpoint(lib: &Library, path: &Path) -> Result<Library, String> {
    let encoded = lib.encode();
    let mut file = File::create_new(path).map_err(|e| format!("{}: {e}", path.display()))?;
    file.write_all(&encoded)
        .and_then(|()| file.sync_all())
        .map_err(|e| e.to_string())?;
    drop(file);
    let mut restored = Vec::new();
    File::open(path)
        .map_err(|e| e.to_string())?
        .take(encoded.len() as u64 + 1)
        .read_to_end(&mut restored)
        .map_err(|e| e.to_string())?;
    if restored != encoded {
        return Err("checkpoint bytes differ".into());
    }
    Library::decode(&restored).map_err(str::to_owned)
}

fn experiment(seed: u64, path: &Path) -> Result<String, String> {
    let [train, validation, support, test] = partitions(seed);
    let task = hash(seed, 1, 0);
    let shift = 1 + task[0] % 7;
    // The XOR key contains exactly one set bit. Therefore the two transforms
    // have distinct call orders for every nonzero shift.
    let key = 1u8 << (task[1] % 8);
    let rotate = |x: u8| x.rotate_left(u32::from(shift));
    let toggle = |x: u8| x ^ key;
    let combine = |x: u8| {
        if task[2] & 1 == 0 {
            toggle(rotate(x))
        } else {
            rotate(toggle(x))
        }
    };

    let mut lib = Library::default();
    // Independent null task. A shuffled lookup table has the same inputs,
    // output alphabet and train/validation budget as discovery.
    let mut shuffled: Vec<u8> = (0..=255).collect();
    shuffled.sort_by_key(|&x| hash(seed, 4, x));
    let noise = |x: u8| shuffled[usize::from(x)];
    let null_accepted = Library::default()
        .discover(&examples(&train, noise), &examples(&validation, noise), 9)?
        .is_some();
    let mut ids = Vec::new();
    let mut generalization = 0;
    for (i, op) in [&rotate as &dyn Fn(u8) -> u8, &toggle]
        .into_iter()
        .enumerate()
    {
        let id = lib
            .discover(&examples(&train, op), &examples(&validation, op), i as u64)?
            .ok_or("stage A: no accepted transform")?;
        ids.push(id);
        generalization += score(&lib, id, &examples(&test, op))?;
    }

    let mut restored = checkpoint(&lib, path)?;
    for &id in &ids {
        for x in 0..=255 {
            if run_byte(&restored, id, x)? != run_byte(&lib, id, x)? {
                return Err("stage C: reload differs".into());
            }
        }
    }
    // With only single transforms in the registry, score both possible goals.
    let mut selection = 0;
    for op in [&rotate as &dyn Fn(u8) -> u8, &toggle] {
        let chosen = choose(&restored, &ids, &examples(&support, op))?
            .ok_or("stage D: ambiguous selector")?;
        selection += score(&restored, chosen, &examples(&test, op))?;
    }

    // Structural holdout: discovery and validation supplied no composed
    // targets. Infer a call graph from support only; the engine nominates
    // one ordered pair and validates it on the remainder of support.
    let probes = examples(&test, combine);
    let observations = examples(&support, combine);
    let (fit, gate) = observations.split_at(8);
    let chosen = restored
        .discover_composition(fit, gate, 2, 4)?
        .ok_or("stage E: no validated composition")?;
    let composition = score(&restored, chosen, &probes)?;
    let frozen = ids
        .iter()
        .map(|&id| score(&restored, id, &probes))
        .collect::<Result<Vec<_>, _>>()?
        .into_iter()
        .max()
        .unwrap_or(0);
    // Uniform over the same four ordered pairs searched by the learner.
    let random = usize::from(task[3] % 4);
    let random_id = restored.compose(ids[random / 2], ids[random % 2], 3)?;
    let random_order = score(&restored, random_id, &probes)?;
    // Select reuse from complete labelled routing vectors. No byte/mask
    // target or registry index is supplied as a hint in the transfer task.
    let shift = usize::from(shift);
    let support_0 = transfer(&restored, ids[0], seed, shift, 5, 15)?.0;
    let support_1 = transfer(&restored, ids[1], seed, shift, 5, 15)?.0;
    let reusable = match support_0.cmp(&support_1) {
        std::cmp::Ordering::Greater => ids[0],
        std::cmp::Ordering::Less => ids[1],
        std::cmp::Ordering::Equal => return Err("stage F: ambiguous transform".into()),
    };
    let (routed, identity) = transfer(&restored, reusable, seed, shift, 3, 255)?;
    let pilot_level = if null_accepted {
        0
    } else if generalization != 320 {
        1
    } else if selection != 320 || composition != 160 || frozen == 160 {
        2
    } else if routed != 256 || identity == 256 {
        3
    } else {
        4
    };
    Ok(format!("Genesis byte-function pilot seed={seed}\nA accepted={}/2 train=48 validation=32 per transform shuffled_accepted={null_accepted}\nB generalization={generalization}/320\nC reload_equivalent=512/512\nD selected={selection}/320 support=16 per goal\nE composition={composition}/160 best_single_oracle={frozen}/160 random_order={random_order}/160 fit=8 gate=8 max_pairs=4\nF routed_vectors={routed}/256 identity={identity}/256 support=16 adapter=supplied\npilot_level={pilot_level} domain=byte_transforms_only\n", ids.len()))
}

fn main() -> Result<(), String> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args.len() != 2 {
        return Err("usage: genesis SEED NEW_CHECKPOINT_FILE".into());
    }
    let seed = args[0]
        .to_str()
        .and_then(|s| s.parse().ok())
        .ok_or("expected an unsigned 64-bit seed")?;
    print!("{}", experiment(seed, Path::new(&args[1]))?);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn splits_cover_each_input_once() {
        for seed in [0, 1, u64::MAX] {
            let mut all: Vec<_> = partitions(seed).into_iter().flatten().collect();
            all.sort();
            assert_eq!(all, (0..=255).collect::<Vec<_>>());
        }
    }

    #[test]
    fn seed_pilot_and_refusal_to_overwrite() {
        let dir = std::env::temp_dir().join(format!("genesis-test-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let file = dir.join("functions.bin");
        let output = experiment(19, &file).unwrap();
        assert!(output.contains("pilot_level=4"));
        assert!(output.contains("generalization=320/320"));
        assert!(output.contains("composition=160/160"));
        assert!(output.contains("routed_vectors=256/256"));
        assert!(experiment(19, &file).is_err());
        std::fs::remove_dir_all(dir).unwrap();
    }
}
