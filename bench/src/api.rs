// Copyright 2026 The vsss-rs-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// What times.rs calls, from this library

use field::Limbs;
use vsss_rs::{Scalars, Share, feldman, shamir};
use word::U256;

// t coefficients of 256 bits, made up and reduced modulo the order
pub fn polynomial(t: usize) -> Vec<Limbs> {
    let field = Scalars::secp256k1().field();
    let mut out = Vec::new();
    let mut x: u64 = 0x9e37_79b9_7f4a_7c15;
    for _ in 0..t {
        let mut limbs = [0u64; 4];
        for limb in limbs.iter_mut() {
            x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            *limb = x;
        }
        out.push(field.element(U256::new(limbs[0], limbs[1], limbs[2], limbs[3])));
    }
    out
}

pub fn split(polynomial: &[Limbs], t: usize, n: usize) -> Vec<Share> {
    shamir::split_secret_with_coefficients(&Scalars::secp256k1(), t, n, polynomial).expect("valid sizes")
}

pub fn combine(shares: &[Share]) -> Limbs {
    shamir::combine(&Scalars::secp256k1(), shares).expect("valid shares")
}

pub fn feldman(polynomial: &[Limbs], t: usize, n: usize) -> (Vec<Share>, feldman::Commitments) {
    feldman::split_secret_with_coefficients_vartime(t, n, polynomial).expect("valid sizes")
}

pub fn verify(commitments: &feldman::Commitments, share: &Share) -> bool {
    feldman::verify_share_vartime(commitments, share)
}
