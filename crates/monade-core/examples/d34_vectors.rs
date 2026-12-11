//! Generate bounded conformance data for the independent model in formal/.
use monade_core::vector::{Address, Vector};

fn emit(r: u8, family: u8, axes: [u8; 8], value: u32) {
    let encoded = Address::from_digits(axes).and_then(|a| Vector::new(r, family, a, value));
    let expected = match encoded {
        Ok(vector) => {
            let bytes = vector.to_bytes();
            assert_eq!(Vector::from_bytes(bytes), Ok(vector));
            u64::from_be_bytes(bytes).to_string()
        }
        Err(_) => "invalid".to_owned(),
    };
    print!("{r} {family}");
    for axis in axes {
        print!(" {axis}");
    }
    println!(" {value} {expected}");
}

fn main() {
    // All headers, asymmetric coordinate patterns and payloads, deterministic order.
    let mut state = 0x3271_a6e5_u32;
    for r in 1..=7 {
        for family in 0..32 {
            for _ in 0..8 {
                state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                let axes = std::array::from_fn(|i| ((state >> (3 * i)) & 7) as u8);
                emit(r, family, axes, state.rotate_left(11));
            }
        }
    }
    emit(1, 27, [0; 8], 255);
    emit(7, 31, [7; 8], 0x0403_0201);
    for r in [0, 8, 255] {
        emit(r, 1, [0; 8], 0);
    }
    for family in [32, 255] {
        emit(1, family, [0; 8], 0);
    }
    for lane in 0..8 {
        let mut axes = [0; 8];
        axes[lane] = 8;
        emit(1, 0, axes, 0);
    }
}
