//! Operations on the eight octal coordinates of a logical D34 address.
//!
//! Axis selection uses bit 0 for D0, the most significant packed lane. Selecting
//! zero axes projects all points to the origin and gives zero distance. The
//! ordinal distances below use a bounded interval 0..=7 on each selected axis.

use crate::vector::Address;

/// Keep selected axes in their original positions and zero the rest.
pub fn project(point: Address, axes: u8) -> Address {
    let mut mask = 0;
    for axis in 0..8 {
        if axes & (1 << axis) != 0 {
            mask |= 7 << (21 - 3 * axis);
        }
    }
    Address::from_bits(point.bits() & mask)
}

/// Apply a reversible 24-bit displacement to the coordinate lanes.
/// Bits above D0 are rejected to prevent a packed word tag from entering a mask.
pub fn xor_mask(point: Address, mask: u32) -> Option<Address> {
    (mask < Address::LIMIT).then(|| Address::from_bits(point.bits() ^ mask))
}

/// Reorder the eight axes: output axis i reads input axis order[i].
/// Reject duplicate or out-of-range indices.
pub fn permute(point: Address, order: [u8; 8]) -> Option<Address> {
    let digits = point.digits();
    let mut seen = 0u8;
    let mut bits = 0;
    for index in order {
        if index >= 8 || seen & (1 << index) != 0 {
            return None;
        }
        seen |= 1 << index;
        bits = bits << 3 | u32::from(digits[usize::from(index)]);
    }
    Some(Address::from_bits(bits))
}

/// Exact comparisons restricted to the selected coordinates.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Distances {
    /// Number of differing bits across selected lanes (at most 24).
    pub bits: u8,
    /// Number of differing octal digits (at most 8).
    pub axes: u8,
    /// Sum of absolute numeric differences (at most 56).
    pub manhattan: u8,
    /// Sum of squared numeric differences (at most 392).
    pub squared_euclidean: u16,
}

/// Compare two addresses, evaluating each selected axis independently.
pub fn distances(left: Address, right: Address, axes: u8) -> Distances {
    let mut result = Distances::default();
    for (axis, (a, b)) in left.digits().into_iter().zip(right.digits()).enumerate() {
        if axes & (1 << axis) == 0 {
            continue;
        }
        let diff = a.abs_diff(b);
        result.bits += (a ^ b).count_ones() as u8;
        result.axes += u8::from(a != b);
        result.manhattan += diff;
        result.squared_euclidean += u16::from(diff).pow(2);
    }
    result
}

/// Visit the origin and every point differing in one selected lane (at most 57
/// points). The origin comes first, then axes D0 through D7, by replacement digit.
pub fn one_axis_neighborhood(origin: Address, axes: u8, mut visit: impl FnMut(Address)) {
    visit(origin);
    for (axis, coordinate) in origin.digits().into_iter().enumerate() {
        if axes & (1 << axis) != 0 {
            for digit in 0..8 {
                if digit != coordinate {
                    let delta = u32::from(digit ^ coordinate) << (21 - 3 * axis);
                    visit(Address::from_bits(origin.bits() ^ delta));
                }
            }
        }
    }
}

/// Visit all points within a selected-bit Hamming radius, origin included. Only
/// radii 0..=3 are supported (at most 2,325 points); larger values give an error
/// before visiting any point. Ordered by a depth-first traversal of increasing
/// packed bit indices. Each point is emitted once, with bounded stack and no heap.
pub fn bit_neighborhood(
    origin: Address,
    axes: u8,
    radius: u8,
    mut visit: impl FnMut(Address),
) -> Result<(), &'static str> {
    fn walk(point: u32, mut remaining: u32, depth: u8, visit: &mut impl FnMut(Address)) {
        visit(Address::from_bits(point));
        if depth != 0 {
            while remaining != 0 {
                let bit = 1 << remaining.trailing_zeros();
                remaining ^= bit;
                walk(point ^ bit, remaining, depth - 1, visit);
            }
        }
    }

    if radius > 3 {
        return Err("logical bit neighborhood supports radius 0 through 3");
    }
    let mask = project(Address::from_bits(Address::LIMIT - 1), axes).bits();
    walk(origin.bits(), mask, radius, &mut visit);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn digit_metrics_and_projection_cover_every_axis_and_mask() {
        let baseline = Address::from_digits([3; 8]).unwrap();
        for axes in 0..=u8::MAX {
            let projected = project(baseline, axes);
            for axis in 0..8 {
                let enabled = axes & (1 << axis) != 0;
                assert_eq!(projected.digits()[axis], if enabled { 3 } else { 0 });
                for a in 0..8u8 {
                    for b in 0..8u8 {
                        let mut digits = baseline.digits();
                        digits[axis] = a;
                        let left = Address::from_digits(digits).unwrap();
                        digits[axis] = b;
                        let right = Address::from_digits(digits).unwrap();
                        let difference = if enabled { a.abs_diff(b) } else { 0 };
                        let distance = distances(left, right, axes);
                        assert_eq!(
                            distance.bits,
                            if enabled {
                                (a ^ b).count_ones() as u8
                            } else {
                                0
                            }
                        );
                        assert_eq!(distance.axes, u8::from(difference != 0));
                        assert_eq!(distance.manhattan, difference);
                        assert_eq!(distance.squared_euclidean, u16::from(difference).pow(2));
                    }
                }
            }
        }
        assert_eq!(
            distances(Address::ZERO, Address::from_bits(0xffffff), 255),
            Distances {
                bits: 24,
                axes: 8,
                manhattan: 56,
                squared_euclidean: 392
            }
        );
    }

    #[test]
    fn prefix_does_not_impose_an_ordinal_or_categorical_distance() {
        let a = Address::ZERO;
        let b = Address::from_digits([1, 0, 0, 0, 0, 0, 0, 0]).unwrap();
        let c = Address::from_digits([0, 0, 0, 0, 0, 0, 0, 7]).unwrap();
        assert_eq!((a.common(b), a.common(c)), (0, 7));
        assert_eq!(distances(a, b, 255).axes, distances(a, c, 255).axes);
        assert!(distances(a, b, 255).manhattan < distances(a, c, 255).manhattan);
    }

    #[test]
    fn transformations_preserve_the_logical_lanes() {
        let point = Address::from_digits([0, 1, 2, 3, 4, 5, 6, 7]).unwrap();
        for bit in 0..24 {
            assert_eq!(
                xor_mask(xor_mask(point, 1 << bit).unwrap(), 1 << bit),
                Some(point)
            );
        }
        assert_eq!(xor_mask(point, 1 << 24), None);
        let order = [7, 6, 5, 4, 3, 2, 1, 0];
        let reverse = permute(point, order).unwrap();
        assert_eq!(reverse.digits(), order);
        assert_eq!(permute(reverse, order), Some(point));
        assert_eq!(permute(point, [0; 8]), None);
        assert_eq!(permute(point, [0, 1, 2, 3, 4, 5, 6, 8]), None);
    }

    #[test]
    fn neighborhoods_agree_with_cardinalities_and_exact_scan() {
        let origin = Address::from_bits(0x134ac7);
        let mut calls = 0;
        assert!(bit_neighborhood(origin, 255, 4, |_| calls += 1).is_err());
        assert_eq!(calls, 0);
        for axes in 0..=u8::MAX {
            let n = 3 * axes.count_ones() as usize;
            let mut neighbors = BTreeSet::new();
            one_axis_neighborhood(origin, axes, |p| {
                assert!(neighbors.insert(p));
                assert_eq!(project(p, !axes), project(origin, !axes));
                assert!(distances(origin, p, 255).axes <= 1);
            });
            assert_eq!(neighbors.len(), 1 + 7 * axes.count_ones() as usize);
            let mut expected = 1;
            for radius in 0..=3 {
                expected += match radius {
                    1 => n,
                    2 => n * n.saturating_sub(1) / 2,
                    3 => n * n.saturating_sub(1) * n.saturating_sub(2) / 6,
                    _ => 0,
                };
                neighbors.clear();
                bit_neighborhood(origin, axes, radius, |p| {
                    assert!(neighbors.insert(p));
                    assert_eq!(project(p, !axes), project(origin, !axes));
                    assert!(distances(origin, p, 255).bits <= radius);
                })
                .unwrap();
                assert_eq!(neighbors.len(), expected);
                if axes == 0b11000000 {
                    let scan = (0..64)
                        .map(|d| Address::from_bits((origin.bits() & !63) | d))
                        .filter(|p| (p.bits() ^ origin.bits()).count_ones() <= u32::from(radius))
                        .collect::<BTreeSet<_>>();
                    assert_eq!(scan, neighbors);
                }
            }
        }
    }
}
