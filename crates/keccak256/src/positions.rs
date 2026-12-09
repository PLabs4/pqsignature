//! Keccak-f\[1600\] one bit position at a time, as `keccak_gkr` proves it.
//!
//! Position `j = z + 64 * (x + 5 * y)` is bit `z` of lane `x + 5 * y`. A round is the linear map `theta, rho, pi`,
//! then `chi`, then `iota`.
//!
//! The rest of the bit view, the layout (`BITS`, `along`) and the adjoint of [`linear`] (`linear_transpose`), is the
//! verifier's `keccak`.

use crate::{PI, RC, RHO, ROUNDS, STATE_LANES};

/// The five positions of a row and slice, which `chi` mixes.
#[inline(always)]
pub fn row_positions(row: usize, z: usize) -> [usize; 5] {
    core::array::from_fn(|x| 64 * (x + 5 * row) + z)
}

/// Whether `iota` flips position `z` of lane 0 in round `round`, counted from 1.
#[inline]
pub fn iota_bit(round: usize, z: usize) -> bool {
    debug_assert!((1..=ROUNDS).contains(&round));
    RC[round - 1] >> z & 1 == 1
}

/// `pi(rho(theta(a)))`, over any XOR group.
pub fn linear<T: Copy + Default>(a: &[T], out: &mut [T], xor: impl Fn(T, T) -> T) {
    let mut c = [T::default(); 5 * 64];
    for x in 0..5 {
        for z in 0..64 {
            c[64 * x + z] = (1..5).fold(a[64 * x + z], |acc, y| xor(acc, a[64 * (x + 5 * y) + z]));
        }
    }
    let mut d = [T::default(); 5 * 64];
    for x in 0..5 {
        for z in 0..64 {
            d[64 * x + z] = xor(c[64 * ((x + 4) % 5) + z], c[64 * ((x + 1) % 5) + (z + 63) % 64]);
        }
    }
    for lane in 0..STATE_LANES {
        let rot = RHO[lane] as usize;
        for z in 0..64 {
            out[64 * PI[lane] + (z + rot) % 64] = xor(a[64 * lane + z], d[64 * (lane % 5) + z]);
        }
    }
}

