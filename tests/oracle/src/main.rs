// Copyright 2026 The vsss-rs-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes the file that `tests/vector_test` replays. Each line is one case:
//!
//! `CURVE T N K`, then the T coefficients of the crate's polynomial, then the N shares that `shamir::split_secret`
//! made from it, at 1, .., N, then K indices of shares in a random order, then the secret that the crate's `combine`
//! gives from those K shares. Numbers of the field are 64 hexadecimal digits, the highest first. CURVE is `k` for the
//! order of secp256k1 and `p` for the order of P-256.
//!
//! Lines that start with `f T N` are Feldman's sharing on secp256k1: the T coefficients, the T commitments that
//! `feldman::split_secret` made to them, each in the 33 bytes of the compressed form of SEC 1, the N share values, and
//! then for each share whether the crate's `verify_share` accepts it with its value plus 1, as 0 or 1.

use ff::PrimeField;
use rand_chacha::ChaCha8Rng;
use rand_core::{Rng, SeedableRng};
use std::io::Write;
use k256::elliptic_curve::group::GroupEncoding;
use vsss_rs::{
    FeldmanVerifierSet, IdentifierPrimeField, Polynomial, PrimeFieldShare, ReadableShareSet, Share, ShareVerifierGroup,
    feldman, shamir,
};

type K256Share = PrimeFieldShare<k256::Scalar>;
type K256Verifier = ShareVerifierGroup<k256::ProjectivePoint>;

fn feldman_case(out: &mut impl Write, seed: u64) {
    let mut pick = ChaCha8Rng::seed_from_u64(seed ^ 0xfe1d);
    let t = 2 + (pick.next_u32() % 5) as usize;
    let n = t + (pick.next_u32() % 4) as usize;
    let secret = IdentifierPrimeField(<k256::Scalar as ff::Field>::random(&mut pick));
    let rng = ChaCha8Rng::seed_from_u64(seed ^ 0xfe1d_0000);
    let mut polynomial = <Vec<K256Share> as Polynomial<K256Share>>::create(t);
    polynomial.fill(&secret, rng.clone(), t).unwrap();
    let (shares, verifiers): (Vec<K256Share>, Vec<K256Verifier>) =
        feldman::split_secret::<K256Share, K256Verifier>(t, n, &secret, None, rng).unwrap();
    write!(out, "f {t} {n}").unwrap();
    hex(out, secret.0.to_repr().as_ref());
    for c in polynomial.coefficients().iter().take(t).skip(1) {
        hex(out, c.identifier().0.to_repr().as_ref());
    }
    // The first verifier is the generator; the commitments follow.
    for v in verifiers.iter().skip(1) {
        hex(out, v.0.to_bytes().as_ref());
    }
    for s in &shares {
        assert!(<Vec<K256Verifier> as FeldmanVerifierSet<K256Share, K256Verifier>>::verify_share(&verifiers, s).is_ok());
        hex(out, s.value().0.to_repr().as_ref());
    }
    for s in &shares {
        let wrong = K256Share::with_identifier_and_value(
            *s.identifier(),
            IdentifierPrimeField(s.value().0 + k256::Scalar::ONE),
        );
        let ok = <Vec<K256Verifier> as FeldmanVerifierSet<K256Share, K256Verifier>>::verify_share(&verifiers, &wrong);
        write!(out, " {}", ok.is_ok() as u8).unwrap();
    }
    writeln!(out).unwrap();
}

fn hex(out: &mut impl Write, bytes: &[u8]) {
    write!(out, " ").unwrap();
    for b in bytes {
        write!(out, "{b:02x}").unwrap();
    }
}

fn case<F: PrimeField>(out: &mut impl Write, curve: char, seed: u64) {
    let mut pick = ChaCha8Rng::seed_from_u64(seed ^ 0x5eed);
    let t = 2 + (pick.next_u32() % 6) as usize;
    let n = t + (pick.next_u32() % 5) as usize;
    let k = t + (pick.next_u32() as usize % (n - t + 1));
    let secret = IdentifierPrimeField(F::random(&mut pick));
    let rng = ChaCha8Rng::seed_from_u64(seed);
    // The crate fills the polynomial from the same generator in `split_secret`.
    let mut polynomial = <Vec<PrimeFieldShare<F>> as Polynomial<PrimeFieldShare<F>>>::create(t);
    polynomial.fill(&secret, rng.clone(), t).unwrap();
    let shares: Vec<PrimeFieldShare<F>> = shamir::split_secret(t, n, &secret, rng).unwrap();
    write!(out, "{curve} {t} {n} {k}").unwrap();
    hex(out, secret.0.to_repr().as_ref());
    for c in polynomial.coefficients().iter().take(t).skip(1) {
        hex(out, c.identifier().0.to_repr().as_ref());
    }
    for (i, s) in shares.iter().enumerate() {
        assert_eq!(s.identifier().0, F::from((i + 1) as u64));
        hex(out, s.value().0.to_repr().as_ref());
    }
    // K shares in a random order
    let mut order: Vec<usize> = (0..n).collect();
    for i in (1..n).rev() {
        let j = pick.next_u32() as usize % (i + 1);
        order.swap(i, j);
    }
    let chosen: Vec<PrimeFieldShare<F>> = order.iter().take(k).map(|&i| shares[i].clone()).collect();
    for &i in order.iter().take(k) {
        write!(out, " {i}").unwrap();
    }
    let combined = chosen.combine().unwrap();
    assert_eq!(combined, secret);
    hex(out, combined.0.to_repr().as_ref());
    writeln!(out).unwrap();
}

fn main() {
    let path = std::env::args().nth(1).expect("the file to write");
    if let Some(folder) = std::path::Path::new(&path).parent() {
        std::fs::create_dir_all(folder).unwrap();
    }
    let mut out = std::io::BufWriter::new(std::fs::File::create(&path).unwrap());
    let cases = 1000;
    for seed in 0..cases {
        case::<k256::Scalar>(&mut out, 'k', seed);
        case::<p256::Scalar>(&mut out, 'p', seed);
    }
    let feldman_cases = 200;
    for seed in 0..feldman_cases {
        feldman_case(&mut out, seed);
    }
    out.flush().unwrap();
    println!("wrote {} cases to {path}", 2 * cases + feldman_cases);
}
