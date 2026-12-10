//! One cycle for every structure that learns (A1, 2026-12-09): propose → evaluate on the
//! second half → accept, as an MDL choice. The same rule on every plane (grammar, recursion):
//! the programs of Logos ([`crate::logos::search`]), the concepts of the words (the exchange,
//! [`crate::concepts::Exchange`]).
//!
//! A structure gives its candidates in a fixed order ([`Learnable::propose`]), the length of
//! each in bits ([`Learnable::cost_bits`]) and the bits each saves at every position of its
//! data, prequentially, over the code it has now ([`Learnable::gains`]). [`learn`] then:
//!
//! - scores every candidate on the first half: its gains there minus its length;
//! - keeps the best [`SHORTLIST`] and confirms them on the second half: a candidate is
//!   accepted if its gain there, minus its length, minus `log2 K` (`K` the candidates tried:
//!   the price of choosing among many), stays above 0 at the lower 95 % bound over blocks of
//!   [`BLOCK`] positions;
//! - gives the accepted, best first, to [`Learnable::apply`].
//!
//! Integers only; candidates scored in parallel in fixed chunks, so the result does not
//! depend on the threads.
//!
//! # Example
//!
//! ```
//! use monade_core::learnable::{learn, Learnable, BLOCK};
//! // Two candidates: one saves 1 bit at every position, one nothing.
//! struct Two(Vec<u8>);
//! impl Learnable for Two {
//!     type Candidate = u8;
//!     fn propose(&self) -> Vec<u8> {
//!         vec![0, 1]
//!     }
//!     fn cost_bits(&self, _: &u8) -> u64 {
//!         8
//!     }
//!     fn gains(&self, c: &u8) -> Vec<i64> {
//!         vec![i64::from(*c) << 16; 64 * BLOCK]
//!     }
//!     fn apply(&mut self, accepted: Vec<(u8, i64)>) {
//!         self.0 = accepted.into_iter().map(|a| a.0).collect();
//!     }
//! }
//! let mut t = Two(Vec::new());
//! assert_eq!(learn(&mut t), 2);
//! assert_eq!(t.0, vec![1]);
//! ```

/// Candidates kept after the first half, confirmed on the second.
pub const SHORTLIST: usize = 16;
/// Positions of a block of the confidence bound (neighbouring positions are correlated).
pub const BLOCK: usize = 256;

/// A structure that learns by the cycle of [`learn`].
pub trait Learnable: Sync {
    /// A candidate change of the structure.
    type Candidate: Send + Sync;
    /// The candidates, in a fixed order (their number is the `K` of the price `log2 K`).
    fn propose(&self) -> Vec<Self::Candidate>;
    /// The length of a candidate in bits (its cost, MDL).
    fn cost_bits(&self, c: &Self::Candidate) -> u64;
    /// The bits (Q16) the candidate saves at every position of the data, over the code the
    /// structure has now, prequentially (counts updated only after each position).
    fn gains(&self, c: &Self::Candidate) -> Vec<i64>;
    /// Takes the candidates accepted with their gains on the second half (Q16), best first.
    fn apply(&mut self, accepted: Vec<(Self::Candidate, i64)>);
}

/// A held-out gain needs at least two complete blocks to estimate dispersion.
/// Reject unrepresentable scores rather than understating the uncertainty.
fn validated_gain(validation: &[i64], penalty: i128) -> Option<i64> {
    let blocks = validation.chunks_exact(BLOCK);
    let k = blocks.len() as i128;
    if k < 2 {
        return None;
    }
    let totals = blocks.map(|block| block.iter().map(|&g| i128::from(g)).sum::<i128>());
    let sum = totals.clone().sum::<i128>();
    let gain = i64::try_from(sum - penalty).ok()?;
    if gain <= 0 {
        return None;
    }
    let mean = sum / k;
    let squared = totals.clone().try_fold(0u128, |acc, total| {
        acc.checked_add((total - mean).unsigned_abs().checked_pow(2)?)
    })?;
    let variance = squared / (k - 1) as u128;
    let bound = 1645 * variance.checked_mul(k as u128)?.isqrt() / 1000;
    (gain as u128 > bound).then_some(gain)
}

/// The cycle: propose, score on the first half, confirm on the second, apply. Returns the
/// candidates tried (`K`).
pub fn learn<L: Learnable>(l: &mut L) -> usize {
    let all = l.propose();
    let tried = all.len();
    if tried == 0 {
        l.apply(Vec::new());
        return 0;
    }
    let me: &L = l;
    let price = i128::from(crate::mix::log2_q16(tried as u64));
    let score = |(ci, c): (usize, L::Candidate)| {
        let gains = me.gains(&c);
        let (training, validation) = gains.split_at(gains.len() / 2);
        let cost = i128::from(me.cost_bits(&c)) << 16;
        let train_gain = training.iter().map(|&g| i128::from(g)).sum::<i128>() - cost;
        let confirmed = validated_gain(validation, cost + price);
        (train_gain, ci, c, confirmed)
    };
    let chunk = tried.div_ceil(8);
    let mut candidates = all.into_iter().enumerate();
    let mut scored = std::thread::scope(|sc| {
        let mut handles = Vec::new();
        while candidates.len() > 0 {
            let batch: Vec<_> = candidates.by_ref().take(chunk).collect();
            handles.push(sc.spawn(move || batch.into_iter().map(score).collect::<Vec<_>>()));
        }
        let mut scores = Vec::with_capacity(tried);
        for worker in handles {
            match worker.join() {
                Ok(batch) => scores.extend(batch),
                Err(panic) => std::panic::resume_unwind(panic),
            }
        }
        scores
    });
    scored.sort_by_key(|s| (core::cmp::Reverse(s.0), s.1));
    let mut confirmed: Vec<_> = scored
        .into_iter()
        .take(SHORTLIST)
        .filter_map(|(_, ci, c, gain)| gain.map(|g| (g, ci, c)))
        .collect();
    confirmed.sort_by_key(|c| (core::cmp::Reverse(c.0), c.1));
    l.apply(confirmed.into_iter().map(|(g, _, c)| (c, g)).collect());
    tried
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_one_block_and_high_variance_gains() {
        let gains = vec![1; 2 * BLOCK];
        assert_eq!(validated_gain(&gains[..BLOCK], 0), None);
        assert_eq!(validated_gain(&gains, 1), Some((2 * BLOCK - 1) as i64));

        // Saturating the variance to a machine word would incorrectly accept.
        let mut uneven = vec![0; 2 * BLOCK];
        uneven[0] = 1 << 48;
        assert_eq!(validated_gain(&uneven, 0), None);
        uneven[BLOCK] = i64::MAX;
        assert_eq!(validated_gain(&uneven, 0), None);
    }

    #[test]
    fn failed_worker_cannot_apply_partial_scores() {
        struct Fail(bool);
        impl Learnable for Fail {
            type Candidate = usize;
            fn propose(&self) -> Vec<usize> {
                (0..16).collect()
            }
            fn cost_bits(&self, _: &usize) -> u64 {
                0
            }
            fn gains(&self, c: &usize) -> Vec<i64> {
                assert_ne!(*c, 5, "injected worker failure");
                vec![1 << 16; 2 * BLOCK]
            }
            fn apply(&mut self, _: Vec<(usize, i64)>) {
                self.0 = true;
            }
        }
        let mut learner = Fail(false);
        assert!(
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| learn(&mut learner))).is_err()
        );
        assert!(!learner.0);
    }
}
