// Copyright 2026 The vsss-rs-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times splitting, combining and Feldman's check on secp256k1. This file also compiles against the Rust crate
// `vsss-rs`, through another `api`, with which it compares: see README.md.

use crate::api;
use std::hint::black_box;
use std::time::Instant;

fn line(name: &str, best: u64, rounds: u64) {
    let hundredths = best * 100 / rounds;
    println!("{:<40} {:>10}.{:02} ns", name, hundredths / 100, hundredths % 100);
}

// The best of 9 runs of `rounds` calls.
macro_rules! time {
    ($name:expr, $rounds:expr, $body:expr) => {{
        let rounds: u64 = $rounds;
        let mut best = u64::MAX;
        for _ in 0..9 {
            let start = Instant::now();
            for _ in 0..rounds {
                $body;
            }
            best = best.min(start.elapsed().as_nanos() as u64);
        }
        line($name, best, rounds);
    }};
}

pub fn all() {
    for (t, n, rounds) in [(2, 3, 20_000), (3, 5, 20_000), (10, 20, 2_000)] {
        let polynomial = api::polynomial(t);
        let shares = api::split(&polynomial, t, n);
        let name = format!("split, {} of {}", t, n);
        time!(&name, rounds, {
            black_box(api::split(black_box(&polynomial), t, n));
        });
        let name = format!("combine {} shares", t);
        time!(&name, rounds, {
            black_box(api::combine(black_box(&shares[..t])));
        });
    }
    for (t, n, rounds) in [(2, 3, 200), (3, 5, 200)] {
        let polynomial = api::polynomial(t);
        let (shares, verifier) = api::feldman(&polynomial, t, n);
        let name = format!("Feldman split, {} of {}", t, n);
        time!(&name, rounds, {
            black_box(api::feldman(black_box(&polynomial), t, n));
        });
        let name = format!("Feldman check, threshold {}", t);
        time!(&name, rounds, {
            assert!(api::verify(black_box(&verifier), black_box(&shares[0])));
        });
    }
}
