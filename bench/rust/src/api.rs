// Copyright 2026 The vsss-rs-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// What times.rs calls, from the crate. The crate's `split_secret` draws the coefficients from a generator; here that
// is a ChaCha8 generator with a fixed seed, whose few blocks cost little next to the arithmetic.

use rand_chacha::ChaCha8Rng;
use rand_core::SeedableRng;
use vsss_rs::{FeldmanVerifierSet, IdentifierPrimeField, PrimeFieldShare, ReadableShareSet, ShareVerifierGroup, feldman, shamir};

type Share = PrimeFieldShare<k256::Scalar>;
type Verifier = ShareVerifierGroup<k256::ProjectivePoint>;

pub fn polynomial(_t: usize) -> IdentifierPrimeField<k256::Scalar> {
    IdentifierPrimeField(k256::Scalar::from(0x9e37_79b9_7f4a_7c15u64))
}

pub fn split(secret: &IdentifierPrimeField<k256::Scalar>, t: usize, n: usize) -> Vec<Share> {
    shamir::split_secret(t, n, secret, ChaCha8Rng::seed_from_u64(1)).expect("valid sizes")
}

pub fn combine(shares: &[Share]) -> IdentifierPrimeField<k256::Scalar> {
    shares.combine().expect("valid shares")
}

pub fn feldman(secret: &IdentifierPrimeField<k256::Scalar>, t: usize, n: usize) -> (Vec<Share>, Vec<Verifier>) {
    feldman::split_secret::<Share, Verifier>(t, n, secret, None, ChaCha8Rng::seed_from_u64(1)).expect("valid sizes")
}

pub fn verify(verifier: &Vec<Verifier>, share: &Share) -> bool {
    <Vec<Verifier> as FeldmanVerifierSet<Share, Verifier>>::verify_share(verifier, share).is_ok()
}
