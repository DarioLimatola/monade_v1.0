//! Bounded truth-table oracle for the original one-byte atom and Tensor8 ABI.
use monade_core::atom::{Atom, Tensor8};

#[test]
fn rejects_every_non_atom_tag_in_each_lane() {
    for invalid in 32..=255 {
        assert!(Atom::from_byte(invalid).is_err());
        for lane in 0..8 {
            let mut word = [0; 8];
            word[lane] = invalid;
            assert!(Tensor8::from_bytes(word).is_err());
        }
    }
}

#[test]
fn every_local_operator_and_neighbor_matches_its_truth_table() {
    // Bit index = (own bit, neighbor bit), from 00 at bit 0 to 11 at bit 3.
    let gates = [0b1000u8, 0b1110, 0b0110, 0b0101];
    let scores = [2, 4, 8, 16, 32, 64, 128, 254];
    for rotation in 0u8..32 {
        // Each output lane sees all 32 legal atoms, with distinct atoms in the other lanes.
        let word = std::array::from_fn(|k| (rotation + 3 * k as u8) % 32);
        let tensor = Tensor8::from_bytes(word).unwrap();
        assert_eq!(tensor.bytes(), word);
        for input in 0u8..=255 {
            let mut output = 0;
            let mut activation = 0;
            for (lane, byte) in word.iter().copied().enumerate() {
                let own = (input >> lane) & 1;
                let neighbor = (input >> (byte % 8)) & 1;
                let bit = (gates[usize::from(byte / 8)] >> (2 * own + neighbor)) & 1;
                output |= bit << lane;
                activation += u32::from(scores[lane]) * u32::from(bit);
            }
            assert_eq!(tensor.step(input), output);
            assert_eq!(tensor.activation(input, scores), activation);
        }
    }
}
