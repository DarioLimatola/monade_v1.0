use monade_core::atom::Tensor8;

pub(super) type Sample = (u8, i16);

/// Exhaustive bounded search over a single native gate, output lane and readout sign.
/// All eight lanes in a tensor share one candidate byte during scoring. Across the
/// 32 candidate tensors this evaluates all 256 ways to choose a gate and own lane.
/// Selecting on training only keeps validation and evaluation labels private.
#[derive(Clone, Copy)]
pub(super) struct GateReadout {
    tensor: Tensor8,
    lane: usize,
    polarity: i16,
}

impl GateReadout {
    pub(super) fn fit(train: &[Sample]) -> Self {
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

    pub(super) fn predict(&self, x: u8) -> i16 {
        let enabled = self.tensor.step(x) & (1 << self.lane) != 0;
        if enabled {
            self.polarity
        } else {
            -self.polarity
        }
    }
}
