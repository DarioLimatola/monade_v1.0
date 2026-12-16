//! Supplied input encodings and fixed feature extractors for Academia.
//! The extractor sees only a stimulus. The task, teacher and target label
//! stay outside this module. Learning concerns the rule over these features.
use monade_core::mix::mix64;

enum Stimulus {
    Logic(u8),
    Sequence([u8; 4]),
    Relations {
        hub: u8,
        edges: [(u8, u8); 5],
    },
    Scene {
        dimensions: usize,
        origin: [u8; 8],
        point: [u8; 8],
    },
    Outcomes([bool; 4]),
    Raster([u8; 8]),
}

fn features(input: Stimulus) -> u8 {
    let bit = |i: usize, on: bool| u8::from(on) << i;
    match input {
        Stimulus::Logic(lanes) => lanes & 7,
        Stimulus::Sequence(samples) => samples
            .windows(2)
            .enumerate()
            .fold(0, |m, (i, pair)| m | bit(i, (pair[0] ^ pair[1]) & 1 != 0)),
        Stimulus::Relations { hub, edges } => (0..3).fold(0, |m, i| {
            let neighbor = hub.wrapping_add(i as u8 + 1);
            m | bit(i, edges.contains(&(hub, neighbor)))
        }),
        Stimulus::Scene {
            dimensions,
            origin,
            point,
        } => (0..3).fold(0, |m, i| {
            let axis = dimensions - 3 + i;
            m | bit(i, point[axis] > origin[axis])
        }),
        Stimulus::Outcomes(y) => (0..3).fold(0, |m, i| m | bit(i, y[i + 1] != y[0])),
        Stimulus::Raster(pixels) => (0..3).fold(0, |m, i| {
            let band = &pixels[2 * i..2 * i + 2];
            m | bit(i, band.iter().any(|r| r & (r >> 1) != 0))
        }),
    }
}

// One baseline and three one-switch interventions, always starting from
// the same initial world. Only paired outcomes reach the feature extractor.
fn interventions(links: u8, initial: u8, background: bool) -> Stimulus {
    let outcome = |x: u8| background ^ ((links & x).count_ones() % 2 == 1);
    Stimulus::Outcomes([0, 1, 2, 4].map(|toggle| outcome(initial ^ toggle)))
}

pub(super) fn observe(kind: usize, bits: u8, salt: u64) -> Result<u8, &'static str> {
    if bits > 7 {
        return Err("invalid stimulus cue");
    }
    let noise = mix64(salt).to_le_bytes();
    let on = |i: usize| bits & (1 << i) != 0;
    let input = match kind {
        0 => Stimulus::Logic((noise[0] & !7) | bits),
        1 => {
            let mut samples = [noise[0], noise[1], noise[2], noise[3]];
            for i in 0..3 {
                samples[i + 1] = (samples[i + 1] & !1) | ((samples[i] & 1) ^ u8::from(on(i)));
            }
            Stimulus::Sequence(samples)
        }
        2 => {
            let hub = noise[0];
            let mut edges = std::array::from_fn(|i| {
                let node = hub.wrapping_add(i as u8 + 1);
                if i >= 3 {
                    (node, node.wrapping_add(1))
                } else if on(i) {
                    (hub, node)
                } else {
                    (node, hub)
                }
            });
            edges.rotate_left(usize::from(noise[1] % 5));
            Stimulus::Relations { hub, edges }
        }
        3 => {
            // Compare positions on the last three active axes. Vary other
            // axes independently and keep each coordinate in 0..=7.
            let dimensions = 3 + usize::from(noise[0] % 6);
            let origin = noise.map(|x| 1 + x % 6);
            let mut point = noise.map(|x| x >> 5);
            for i in 0..3 {
                let axis = dimensions - 3 + i;
                point[axis] = if on(i) {
                    origin[axis] + 1
                } else {
                    origin[axis] - 1
                };
            }
            Stimulus::Scene {
                dimensions,
                origin,
                point,
            }
        }
        4 => interventions(bits, noise[0] & 7, noise[1] & 1 != 0),
        5 => {
            // Three translated dominoes in separate bands. The last two
            // rows carry arbitrary pixels outside the region of interest.
            let mut pixels = [0; 8];
            pixels[6..].copy_from_slice(&noise[6..]);
            for i in 0..3 {
                let x = noise[i] % 7;
                if on(i) {
                    pixels[2 * i + usize::from(noise[3 + i] & 1)] = 3 << x;
                } else {
                    pixels[2 * i..2 * i + 2].fill(1 << x);
                }
            }
            Stimulus::Raster(pixels)
        }
        _ => return Err("invalid stimulus kind"),
    };
    Ok(features(input))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn supplied_encodings_preserve_all_cues() {
        for kind in 0..6 {
            for bits in 0..8 {
                for salt in (0..64).chain([u64::MAX]) {
                    assert_eq!(observe(kind, bits, salt), Ok(bits));
                }
            }
        }
        assert!(observe(6, 0, 0).is_err());
        assert!(observe(1, 8, 0).is_err());
    }

    #[test]
    fn isolated_effects_and_direct_observations() {
        for start in 0..8 {
            for links in 0..8 {
                for background in [true, false] {
                    assert_eq!(features(interventions(links, start, background)), links);
                }
            }
        }
        assert_eq!(features(Stimulus::Outcomes([true, false, false, true])), 3);
        assert_eq!(features(Stimulus::Sequence([0, 3, 7, 4])), 5);
        assert_eq!(
            features(Stimulus::Relations {
                hub: 1,
                edges: [(2, 1), (3, 1), (1, 4), (3, 4), (2, 3)]
            }),
            4
        );
        assert_eq!(
            features(Stimulus::Raster([0, 3, 4, 4, 192, 0, 255, 255])),
            5
        );
    }
}
