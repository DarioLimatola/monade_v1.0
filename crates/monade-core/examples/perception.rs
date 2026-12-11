//! Synthetic bidirectional retrieval from the anchored world renderer.
//! Each trial teaches four opaque symbols denoting a shape in one half of
//! the view. Shape, position, radius and shade are visible only as pixels to
//! the learner. Training and evaluation use disjoint appearance/location cells.
//! The fixed foreground normalization is supplied, not a learned detector.

use monade_core::mix::mix64;
use monade_core::relation::World;
use monade_core::world::{Object, ObjectId, Scene, Shape, View, ViewAxis};

const SIDE: usize = 32;
const CLASSES: usize = 4;
const DESCRIPTORS: usize = 72;
type Pixels = Vec<u8>;
type Descriptor = [i64; DESCRIPTORS];

#[derive(Clone, Copy)]
struct Nuisance {
    position: usize,
    appearance: usize,
    size: usize,
}

impl Nuisance {
    fn held(self) -> bool {
        (self.position + self.size).is_multiple_of(4)
    }
}

fn cells() -> impl Iterator<Item = Nuisance> {
    (0..8).flat_map(|position| {
        (0..8).flat_map(move |appearance| {
            (0..3).map(move |size| Nuisance {
                position,
                appearance,
                size,
            })
        })
    })
}

fn render(class: usize, n: Nuisance) -> Pixels {
    let x = 4 + n.position % 6 + (class % 2) * 16;
    let y = 5 + n.position * 3;
    let object = Object {
        center: [x as i16, y as i16, 8],
        radius: 2 + n.size as u8,
        shade: 40 + n.appearance as u8 * 27,
        shape: if class < 2 { Shape::Ball } else { Shape::Cube },
    };
    Scene::new(World::Imagined(1), 0, &[(ObjectId(1), object)])
        .unwrap()
        .render(View {
            origin: [0, 0, 0],
            axis: ViewAxis::Front,
            width: SIDE as u8,
            height: SIDE as u8,
        })
        .unwrap()
}

// A normalized 8-by-8 silhouette plus horizontal and vertical occupancy by
// quartile. Keep foreground intensity out of the shape coordinates.
fn describe(pixels: &[u8]) -> Option<Descriptor> {
    if pixels.len() != SIDE * SIDE {
        return None;
    }
    let mut lo = [SIDE; 2];
    let mut hi = [0; 2];
    let mut f = [0; DESCRIPTORS];
    let mut area = 0;
    for (i, _) in pixels.iter().enumerate().filter(|(_, p)| **p != 0) {
        let x = i % SIDE;
        let y = i / SIDE;
        lo = [lo[0].min(x), lo[1].min(y)];
        hi = [hi[0].max(x), hi[1].max(y)];
        f[64 + x / 8] += 256;
        f[68 + y / 8] += 256;
        area += 1;
    }
    if area == 0 {
        return None;
    }
    for v in &mut f[64..] {
        *v /= area;
    }
    for y in 0..8 {
        for x in 0..8 {
            let px = lo[0] + (2 * x + 1) * (hi[0] - lo[0] + 1) / 16;
            let py = lo[1] + (2 * y + 1) * (hi[1] - lo[1] + 1) / 16;
            f[y * 8 + x] = if pixels[py * SIDE + px] == 0 { 0 } else { 256 };
        }
    }
    Some(f)
}

fn shuffle<T>(values: &mut [T], mut seed: u64) {
    for last in (1..values.len()).rev() {
        seed = mix64(seed);
        values.swap(last, (seed % (last as u64 + 1)) as usize);
    }
}

#[derive(Clone)]
struct Associations {
    mean: [Descriptor; CLASSES],
    weight: Descriptor,
}

impl Associations {
    fn fit(rows: &[(Descriptor, usize)], select_features: bool) -> Self {
        let mut mean = [[0; DESCRIPTORS]; CLASSES];
        let mut count = [0; CLASSES];
        for (f, label) in rows {
            count[*label] += 1;
            for (s, x) in mean[*label].iter_mut().zip(f) {
                *s += x;
            }
        }
        for (sum, n) in mean.iter_mut().zip(count) {
            assert!(n > 0);
            for s in sum {
                *s /= n;
            }
        }
        let mut weight = [1; DESCRIPTORS];
        if select_features {
            for i in 0..DESCRIPTORS {
                let average = mean.iter().map(|m| m[i]).sum::<i64>() / CLASSES as i64;
                let between =
                    mean.iter().map(|m| (m[i] - average).pow(2)).sum::<i64>() / CLASSES as i64;
                let within = rows
                    .iter()
                    .map(|(f, l)| (f[i] - mean[*l][i]).pow(2))
                    .sum::<i64>()
                    / rows.len() as i64;
                weight[i] = (between / (within + 1)).min(256);
            }
        }
        Self { mean, weight }
    }

    fn distance(&self, image: &Descriptor, symbol: usize) -> i64 {
        image
            .iter()
            .zip(self.mean[symbol])
            .zip(self.weight)
            .map(|((&x, m), w)| (x - m).pow(2) * w)
            .sum()
    }
    fn symbol(&self, image: &Descriptor) -> Option<usize> {
        unique_min((0..CLASSES).map(|s| self.distance(image, s)))
    }
    fn image(&self, symbol: usize, gallery: &[Descriptor]) -> Option<usize> {
        unique_min(gallery.iter().map(|image| self.distance(image, symbol)))
    }
}

fn unique_min(scores: impl Iterator<Item = i64>) -> Option<usize> {
    let mut best = i64::MAX;
    let mut choice = None;
    for (i, cost) in scores.enumerate() {
        if cost < best {
            best = cost;
            choice = Some(i);
        } else if cost == best {
            choice = None;
        }
    }
    choice
}

#[derive(Default, Debug)]
struct Score {
    probes: usize,
    forward: usize,
    reverse: usize,
    abstain_forward: usize,
    abstain_reverse: usize,
}

fn trial(seed: u64) -> [Score; 4] {
    let mut names = [0, 1, 2, 3];
    shuffle(&mut names, seed);
    let mut train = Vec::new();
    for n in cells().filter(|n| !n.held()) {
        for (class, &label) in names.iter().enumerate() {
            train.push((describe(&render(class, n)).unwrap(), label));
        }
    }
    let paired = Associations::fit(&train, true);
    let unweighted = Associations::fit(&train, false);
    let mut labels: Vec<_> = train.iter().map(|r| r.1).collect();
    shuffle(&mut labels, mix64(seed ^ 0x73));
    for (row, label) in train.iter_mut().zip(labels) {
        row.1 = label;
    }
    let shuffled = Associations::fit(&train, true);
    let shuffled_unweighted = Associations::fit(&train, false);
    let models = [paired, unweighted, shuffled, shuffled_unweighted];
    let mut scores: [Score; 4] = Default::default();
    for (group, n) in cells().filter(|n| n.held()).enumerate() {
        let mut order = [0, 1, 2, 3];
        shuffle(&mut order, mix64(seed ^ group as u64));
        let gallery = order.map(|class| describe(&render(class, n)).unwrap());
        for (model, score) in models.iter().zip(&mut scores) {
            for (index, class) in order.iter().copied().enumerate() {
                let predicted = model.symbol(&gallery[index]);
                let retrieved = model.image(names[class], &gallery);
                score.probes += 1;
                score.forward += usize::from(predicted == Some(names[class]));
                score.reverse += usize::from(retrieved == Some(index));
                score.abstain_forward += usize::from(predicted.is_none());
                score.abstain_reverse += usize::from(retrieved.is_none());
            }
        }
    }
    scores
}

fn main() {
    println!("seed,model,probes,image_to_symbol,symbol_to_image,abstain_forward,abstain_reverse");
    for seed in 0..8 {
        for (name, score) in [
            "weighted",
            "fixed-features",
            "shuffled-pairs",
            "shuffled-fixed",
        ]
        .into_iter()
        .zip(trial(seed))
        {
            println!(
                "{seed},{name},{},{},{},{},{}",
                score.probes,
                score.forward,
                score.reverse,
                score.abstain_forward,
                score.abstain_reverse
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn held_pixels_are_disjoint_and_blank_has_no_descriptor() {
        let mut train = BTreeSet::new();
        for n in cells().filter(|n| !n.held()) {
            for class in 0..4 {
                train.insert(
                    render(class, n)
                        .into_iter()
                        .map(|p| p != 0)
                        .collect::<Vec<_>>(),
                );
            }
        }
        for n in cells().filter(|n| n.held()) {
            for class in 0..4 {
                let silhouette = render(class, n)
                    .into_iter()
                    .map(|p| p != 0)
                    .collect::<Vec<_>>();
                assert!(!train.contains(&silhouette));
            }
        }
        assert!(describe(&[0; SIDE * SIDE]).is_none());
        assert_eq!(unique_min([1, 0, 0].into_iter()), None);
    }

    #[test]
    fn learns_bidirectional_pairing_on_withheld_cells() {
        let [learned, _, shuffled, _] = trial(123);
        assert_eq!(learned.probes, 192);
        assert!(learned.forward > shuffled.forward && learned.reverse > shuffled.reverse);
        assert!(learned.forward * 2 > learned.probes && learned.reverse * 2 > learned.probes);
    }
}
