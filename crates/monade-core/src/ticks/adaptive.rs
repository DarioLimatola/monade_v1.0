//! Optional supervised readouts for synchronous Tensor8 experiments.
//! Readouts observe completed ticks. Their decisions never drive a gate or the
//! predictive mixer. A bare Network has no readout allocation or format change.

use super::{Context, Lanes, Network, UnitId};

/// A signed integer perceptron. Neither the bias nor the weights have
/// lifecycle or confidence semantics. A zero margin predicts true.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Readout {
    weights: [i16; 8],
    bias: i32,
}

impl Readout {
    /// Explicit initial values, e.g. for a frozen control.
    pub const fn new(weights: [i16; 8], bias: i32) -> Self {
        Self { weights, bias }
    }

    /// The eight latent coefficients, in lane order.
    pub const fn weights(self) -> [i16; 8] {
        self.weights
    }

    /// Additive bias in the same integer units as the coefficients.
    pub const fn bias(self) -> i32 {
        self.bias
    }

    fn features(input: Lanes) -> impl Iterator<Item = (usize, i16)> {
        let (bits, known) = input.parts();
        (0..8)
            .filter(move |&i| known & (1 << i) != 0)
            .map(move |i| (i, if bits & (1 << i) == 0 { -1 } else { 1 }))
    }

    /// Signed sum on known lanes, or abstention when no input is known.
    /// Widen before multiplication so negating i16::MIN is exact.
    pub fn margin(&self, input: Lanes) -> Option<i64> {
        if input.known == 0 {
            return None;
        }
        let mut sum = i64::from(self.bias);
        for (i, sign) in Self::features(input) {
            sum += i64::from(self.weights[i]) * i64::from(sign);
        }
        Some(sum)
    }

    /// Threshold decision on known evidence.
    pub fn predict(&self, input: Lanes) -> Option<bool> {
        self.margin(input).map(|m| m >= 0)
    }

    /// Unit-rate mistake update. Returns true on a mistake, even if a
    /// coefficient saturates. Missing labels and abstentions cause no update.
    pub fn learn(&mut self, input: Lanes, target: Option<bool>) -> bool {
        let (Some(predicted), Some(target)) = (self.predict(input), target) else {
            return false;
        };
        if target == predicted {
            return false;
        }
        let delta: i16 = if target { 1 } else { -1 };
        for (i, sign) in Self::features(input) {
            self.weights[i] = self.weights[i].saturating_add(delta * sign);
        }
        self.bias = self.bias.saturating_add(i32::from(delta));
        true
    }
}

#[derive(Clone, Copy, Debug)]
struct Head {
    id: UnitId,
    model: Readout,
    labeled: bool,
}

/// A fixed network with sparse readouts attached by stable ID. A caller that
/// needs fresh state for a different world creates a new network. This learner
/// has no RNG, momentum, delayed reward or replay buffer. The caller must
/// distinguish tasks and forks when assigning episode IDs and routing labels.
pub struct AdaptiveNetwork {
    network: Network,
    heads: Vec<Head>,
}

const MAGIC: &[u8] = b"MREAD\x01";
const RECORD: usize = 4 + 8 * 2 + 4 + 1;

impl AdaptiveNetwork {
    /// Attach one zero-initialized readout to each selected unit. The order
    /// of IDs does not affect execution or the combined snapshot.
    pub fn new(network: Network, ids: &[UnitId]) -> Result<Self, &'static str> {
        if ids.is_empty() || ids.len() > network.ids.len() || network.tick != 0 {
            return Err("select readouts on a fresh network");
        }
        let mut heads = Vec::with_capacity(ids.len());
        for &id in ids {
            if network.ids.binary_search(&id).is_err() {
                return Err("unknown readout unit");
            }
            heads.push(Head {
                id,
                model: Readout::default(),
                labeled: false,
            });
        }
        heads.sort_unstable_by_key(|h| h.id);
        if heads.windows(2).any(|p| p[0].id == p[1].id) {
            return Err("duplicate readout unit");
        }
        Ok(Self { network, heads })
    }

    fn index(&self, id: UnitId) -> Result<usize, &'static str> {
        self.heads
            .binary_search_by_key(&id, |h| h.id)
            .map_err(|_| "no readout for unit")
    }

    /// Advance the underlying network, paying the same tick fuel. Each
    /// prediction reads up to eight lanes. A mistake adds a second pass over
    /// the known lanes and a bias update.
    pub fn advance(
        &mut self,
        context: Context,
        input: Lanes,
        fuel: usize,
    ) -> Result<u64, &'static str> {
        let tick = self.network.advance(context, input, fuel)?;
        for h in &mut self.heads {
            h.labeled = false;
        }
        Ok(tick)
    }

    /// Inspect a readout without changing the state.
    pub fn readout(&self, id: UnitId) -> Result<Readout, &'static str> {
        Ok(self.heads[self.index(id)?].model)
    }

    /// Decide from a named unit's latest completed output. Initial outputs are unknown.
    pub fn predict(&self, id: UnitId) -> Result<Option<bool>, &'static str> {
        let model = self.readout(id)?;
        Ok(model.predict(self.network.output(id).ok_or("missing output")?))
    }

    /// Apply at most one known label per readout and tick, even when correct.
    /// A missing label leaves the slot open. A label with all features missing
    /// is recorded as consumed but cannot train a bias from no evidence.
    /// Returns true only for a pre-update mistake. To distinguish correct
    /// decisions from abstentions call predict before teaching.
    pub fn teach(
        &mut self,
        context: Context,
        tick: u64,
        id: UnitId,
        label: Option<bool>,
    ) -> Result<bool, &'static str> {
        if context != self.network.context || tick == 0 || tick != self.network.tick {
            return Err("feedback does not match the current tick");
        }
        let index = self.index(id)?;
        let head = &mut self.heads[index];
        if head.labeled {
            return Err("duplicate feedback");
        }
        let lanes = self.network.output(id).ok_or("missing output")?;
        head.labeled = label.is_some();
        Ok(head.model.learn(lanes, label))
    }

    /// Experimental version 1. Sorted fixed-width readout records, followed by
    /// the complete legacy tick snapshot and a digest over both. The caller
    /// supplies the same topology and context on restore.
    pub fn snapshot(&self) -> Vec<u8> {
        let mut out = MAGIC.to_vec();
        out.extend((self.heads.len() as u16).to_le_bytes());
        for h in &self.heads {
            out.extend(h.id.0.to_le_bytes());
            for w in h.model.weights {
                out.extend(w.to_le_bytes());
            }
            out.extend(h.model.bias.to_le_bytes());
            out.push(u8::from(h.labeled));
        }
        out.extend(self.network.snapshot());
        out.extend(*blake3::hash(&out).as_bytes());
        out
    }

    /// Validate both layers before changing either. The trusted network
    /// bounds all lengths. A digest detects corruption, not forgery.
    pub fn restore(&mut self, data: &[u8]) -> Result<(), &'static str> {
        let header = MAGIC.len() + 2;
        let end = header + RECORD * self.heads.len();
        if data.len() < end + 32
            || !data.starts_with(MAGIC)
            || data[MAGIC.len()..header] != (self.heads.len() as u16).to_le_bytes()
        {
            return Err("incompatible adaptive snapshot");
        }
        let (body, digest) = data.split_at(data.len() - 32);
        // The inner validator checks the exact length before either hash.
        let (tick, payload) = self.network.validate_snapshot(&body[end..])?;
        if blake3::hash(body).as_bytes() != digest {
            return Err("adaptive snapshot digest mismatch");
        }
        let mut heads = self.heads.clone();
        for (h, row) in heads.iter_mut().zip(body[header..end].chunks_exact(RECORD)) {
            if row[..4] != h.id.0.to_le_bytes() || row[24] > 1 {
                return Err("invalid readout identity or feedback flag");
            }
            for (w, bytes) in h.model.weights.iter_mut().zip(row[4..20].chunks_exact(2)) {
                *w = i16::from_le_bytes([bytes[0], bytes[1]]);
            }
            h.model.bias = i32::from_le_bytes(row[20..24].try_into().map_err(|_| "bias width")?);
            h.labeled = row[24] == 1;
            if tick == 0 && (h.labeled || h.model != Readout::default()) {
                return Err("nonempty initial readout");
            }
        }
        self.network.install(tick, payload);
        self.heads = heads;
        Ok(())
    }
}
