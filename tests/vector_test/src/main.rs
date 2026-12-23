// Copyright 2026 The vsss-rs-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Replays the file that tests/oracle wrote, after some checks of its own. For each case it splits the crate's
// polynomial and compares the shares with the crate's, byte for byte, and then combines the crate's shares in the
// order that the line gives and compares the secret. For Feldman's cases it compares the commitments with the crate's,
// and checks that each share is accepted and that it is refused, as by the crate, with its value plus 1.

mod worked;

use field::Limbs;
use vsss_rs::{Scalars, Share, feldman, shamir};

fn number(data: &[u8], from: usize) -> (usize, usize) {
    let mut i = from;
    let mut value = 0;
    while i < data.len() && data[i] != b' ' && data[i] != b'\n' {
        value = value * 10 + (data[i] - b'0') as usize;
        i += 1;
    }
    (value, i + 1)
}

fn digit(byte: u8) -> u8 {
    if byte < b'a' { byte - b'0' } else { byte - b'a' + 10 }
}

// 32 bytes from 64 hexadecimal digits, and where the next field starts
fn bytes(data: &[u8], from: usize) -> ([u8; 32], usize) {
    let mut out = [0u8; 32];
    let mut i = 0;
    while i < 32 {
        out[i] = digit(data[from + 2 * i]) * 16 + digit(data[from + 2 * i + 1]);
        i += 1;
    }
    (out, from + 65)
}

fn element(scalars: &Scalars, data: &[u8], from: usize) -> (Limbs, usize) {
    let (b, next) = bytes(data, from);
    (scalars.read(&b).expect("a number below the order"), next)
}

// Whether a commitment is the point in the crate's 33 bytes at `from`
fn same_commitment(c: &feldman::Commitments, i: usize, data: &[u8], from: usize) -> bool {
    match c.coordinates(i) {
        None => false,
        Some((x, y)) => {
            let prefix = 2 + (y[31] & 1);
            let mut good = digit(data[from]) * 16 + digit(data[from + 1]) == prefix;
            let (theirs, _) = bytes(data, from + 2);
            good = good && theirs == x;
            good
        }
    }
}

fn feldman_case(data: &[u8], from: usize) -> (bool, usize) {
    let scalars = Scalars::secp256k1();
    let field = scalars.field();
    let (t, at) = number(data, from + 2);
    let (n, mut at) = number(data, at);
    let mut coefficients = Vec::new();
    for _ in 0..t {
        let (c, next) = element(&scalars, data, at);
        coefficients.push(c);
        at = next;
    }
    let mut good = true;
    let (shares, commitments) =
        feldman::split_secret_with_coefficients_vartime(t, n, &coefficients).expect("a valid size");
    good = good && commitments.len() == t;
    for i in 0..t {
        good = good && same_commitment(&commitments, i, data, at);
        at += 67;
    }
    let mut values = Vec::new();
    for i in 0..n {
        let (b, next) = bytes(data, at);
        at = next;
        good = good && field.to_be_bytes(shares[i].value()) == b;
        good = good && feldman::verify_share_vartime(&commitments, &shares[i]);
        values.push(b);
    }
    for i in 0..n {
        let (accepted, next) = number(data, at);
        at = next;
        // The value plus 1, in bytes; it is the order only by a chance of 1 in the order.
        let mut b = values[i];
        let mut j = 32;
        let mut carry = true;
        while carry && j > 0 {
            j -= 1;
            carry = b[j] == 255;
            b[j] = b[j].wrapping_add(1);
        }
        match scalars.read(&b) {
            Some(v) => {
                let wrong = Share::with_identifier_and_value(shares[i].identifier(), v);
                good = good && feldman::verify_share_vartime(&commitments, &wrong) == (accepted == 1);
            }
            None => good = false,
        }
    }
    (good, at)
}

// Whether the case on the line at `from` agrees, and where the next line starts
fn case(data: &[u8], from: usize) -> (bool, usize) {
    let scalars = if data[from] == b'k' { Scalars::secp256k1() } else { Scalars::p256() };
    let field = scalars.field();
    let (t, at) = number(data, from + 2);
    let (n, at) = number(data, at);
    let (k, mut at) = number(data, at);
    let mut coefficients = Vec::new();
    for _ in 0..t {
        let (c, next) = element(&scalars, data, at);
        coefficients.push(c);
        at = next;
    }
    let mut good = true;
    let shares = shamir::split_secret_with_coefficients(&scalars, t, n, &coefficients).expect("a valid size");
    let mut theirs = Vec::new();
    for i in 0..n {
        let (b, next) = bytes(data, at);
        at = next;
        good = good && field.to_be_bytes(shares[i].value()) == b;
        good = good && field.number(shares[i].identifier()).saturating_u64() == (i + 1) as u64;
        let value = scalars.read(&b).expect("a number below the order");
        theirs.push(Share::with_identifier_and_value(shares[i].identifier(), value));
    }
    let mut chosen = Vec::new();
    for _ in 0..k {
        let (i, next) = number(data, at);
        at = next;
        chosen.push(theirs[i]);
    }
    let (secret, next) = bytes(data, at);
    at = next;
    match shamir::combine(&scalars, &chosen) {
        Ok(s) => good = good && field.to_be_bytes(s) == secret,
        Err(_) => good = false,
    }
    // One share too few gives some value, but not the secret, unless by a chance of 1 in the order.
    if t > 2 {
        match shamir::combine(&scalars, &chosen[..t - 1]) {
            Ok(s) => good = good && field.to_be_bytes(s) != secret,
            Err(_) => good = false,
        }
    }
    (good, at)
}

fn main() {
    let path = match std::env::args().nth(1) {
        Some(path) => path,
        None => {
            println!("name the file that tests/oracle wrote");
            std::process::exit(2);
        }
    };
    let data = match std::fs::read(&path) {
        Ok(data) => data,
        Err(_) => {
            println!("cannot read {}", path);
            std::process::exit(2);
        }
    };
    let (wrong, all) = worked::check();
    println!("worked examples: {} of {} right", all - wrong, all);
    let mut passed = 0;
    let mut failed = 0;
    let mut from = 0;
    while from < data.len() {
        let (good, next) = if data[from] == b'f' { feldman_case(&data, from) } else { case(&data, from) };
        if good {
            passed += 1;
        } else {
            failed += 1;
            println!("wrong: the case at byte {}", from);
        }
        from = next;
    }
    println!("vector_test: {} passed, {} failed", passed, failed);
    if failed > 0 || wrong > 0 {
        std::process::exit(1);
    }
}
