//! Exhaustive byte/mask checks for a finite set of signed readout parameters.
use monade_core::ticks::{adaptive::Readout, Lanes};

// Sum selected coefficients directly from the raw input, independently of
// the production lane iterator, canonicalization and sign multiplication.
fn subset(weights: [i16; 8], mut mask: u8) -> i64 {
    let mut total = 0;
    while mask != 0 {
        total += i64::from(weights[mask.trailing_zeros() as usize]);
        mask &= mask - 1;
    }
    total
}

#[test]
fn masked_margins_and_single_step_updates_match_integer_oracle() {
    for (weights, bias) in [
        ([0; 8], 0),
        ([i16::MIN, 17, -11, 0, 3, -5, 1, i16::MAX], -1),
        ([i16::MIN; 8], i32::MIN),
        ([i16::MIN; 8], i32::MAX),
        ([i16::MAX; 8], i32::MIN),
        ([i16::MAX; 8], i32::MAX),
    ] {
        let initial = Readout::new(weights, bias);
        for known in 0..=u8::MAX {
            for raw in 0..=u8::MAX {
                let input = Lanes::new(raw, known);
                let ones = subset(weights, raw & known);
                let zeros = subset(weights, !raw & known);
                let margin = (known != 0).then_some(i64::from(bias) + ones - zeros);
                let decision = margin.map(|value| value >= 0);
                assert_eq!(initial.margin(input), margin);
                assert_eq!(initial.predict(input), decision);

                for label in [None, Some(false), Some(true)] {
                    let change: i32 = match (decision, label) {
                        (Some(false), Some(true)) => 1,
                        (Some(true), Some(false)) => -1,
                        _ => 0,
                    };
                    let mut learned = initial;
                    assert_eq!(learned.learn(input, label), change != 0);
                    let expected = std::array::from_fn(|i| {
                        let bit = 1 << i;
                        let value = i32::from(weights[i]);
                        let next = if known & bit == 0 {
                            value
                        } else if raw & bit == 0 {
                            value - change
                        } else {
                            value + change
                        };
                        next.clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as i16
                    });
                    assert_eq!(learned.weights(), expected);
                    // At either bias limit, even eight extreme coefficients
                    // cannot flip the decision. Any mistake moves bias inward.
                    assert_eq!(
                        i64::from(learned.bias()),
                        i64::from(bias) + i64::from(change)
                    );
                }
            }
        }
    }
}
