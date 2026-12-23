// Copyright 2026 The vsss-rs-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Small cases worked by hand, and the errors of the crate

use field::{Field, Limbs};
use vsss_rs::{Error, Scalars, Share, feldman, shamir};
use word::U256;

fn small(field: &Field, n: u64) -> Limbs {
    field.element(U256::from_u64(n))
}

fn secret_of(field: &Field) -> Limbs {
    field.element(U256::from_u64(1))
}

fn is(field: &Field, a: Limbs, n: u64) -> bool {
    field.number(a).saturating_u64() == n
}

// Whether the first t and the last t shares of a random split give the secret, and two splits differ
fn random_split(scalars: &Scalars, t: usize, n: usize) -> bool {
    let field = scalars.field();
    let secret = small(&field, 0xc0ffee);
    let shares = shamir::split_secret(scalars, t, n, secret).unwrap();
    let again = shamir::split_secret(scalars, t, n, secret).unwrap();
    let want = field.to_be_bytes(secret);
    field.to_be_bytes(shamir::combine(scalars, &shares[n - t..]).unwrap()) == want
        && field.to_be_bytes(shamir::combine(scalars, &shares[..t]).unwrap()) == want
        && field.to_be_bytes(shares[0].value()) != field.to_be_bytes(again[0].value())
}

pub fn check() -> (u32, u32) {
    let scalars = Scalars::secp256k1();
    let f = scalars.field();
    let mut wrong = 0;
    let mut all = 0;
    let mut expect = |good: bool, what: &str| {
        all += 1;
        if !good {
            wrong += 1;
            println!("wrong: {}", what);
        }
    };

    // f(x) = 5 + 3 x + 2 x^2: 10, 19 and 32 at 1, 2 and 3
    let coefficients = [small(&f, 5), small(&f, 3), small(&f, 2)];
    let shares = shamir::split_secret_with_coefficients(&scalars, 3, 5, &coefficients).unwrap();
    expect(shares.len() == 5, "five shares");
    expect(is(&f, shares[0].value(), 10) && is(&f, shares[1].value(), 19) && is(&f, shares[2].value(), 32), "values");
    expect(is(&f, shamir::combine(&scalars, &shares[..3]).unwrap(), 5), "the first three give 5");
    expect(is(&f, shamir::combine(&scalars, &shares[2..]).unwrap(), 5), "the last three give 5");
    expect(is(&f, shamir::combine(&scalars, &shares).unwrap(), 5), "all five give 5");
    let reversed = [shares[4], shares[1], shares[3]];
    expect(is(&f, shamir::combine(&scalars, &reversed).unwrap(), 5), "in another order");
    // Two shares lie on a line, and 10 and 19 at 1 and 2 give 1 at 0.
    expect(is(&f, shamir::combine(&scalars, &shares[..2]).unwrap(), 1), "two shares give the line's value");

    expect(shamir::split_secret_with_coefficients(&scalars, 1, 5, &coefficients[..1]).err() == Some(Error::SharingMinThreshold),
        "a threshold of 1");
    expect(shamir::split_secret_with_coefficients(&scalars, 3, 2, &coefficients).err() == Some(Error::SharingLimitLessThanThreshold),
        "fewer shares than the threshold");
    expect(shamir::split_secret_with_coefficients(&scalars, 2, 5, &coefficients).err() == Some(Error::InvalidSizeRequest),
        "three coefficients for a threshold of 2");
    expect(shamir::combine(&scalars, &shares[..1]).err() == Some(Error::SharingMinThreshold), "one share");
    let twice = [shares[0], shares[1], shares[0]];
    expect(shamir::combine(&scalars, &twice).err() == Some(Error::SharingDuplicateIdentifier), "an identifier twice");
    let at_zero = [Share::with_identifier_and_value(small(&f, 0), small(&f, 5)), shares[1]];
    expect(shamir::combine(&scalars, &at_zero).err() == Some(Error::SharingInvalidIdentifier), "an identifier of 0");
    // Random splits, on both curves: any t shares give the secret back, and Feldman's check accepts each share.
    expect(random_split(&Scalars::secp256k1(), 3, 5), "a random split of 3 of 5 on secp256k1");
    expect(random_split(&Scalars::p256(), 4, 6), "a random split of 4 of 6 on P-256");
    let (shares, commitments) = feldman::split_secret_vartime(3, 4, small(&f, 77)).unwrap();
    let mut checks = true;
    for share in &shares {
        checks = checks && feldman::verify_share_vartime(&commitments, share);
    }
    expect(checks, "Feldman's random split, every share checks");
    expect(is(&f, shamir::combine(&scalars, &shares[1..]).unwrap(), 77), "Feldman's random split gives the secret back");
    expect(shamir::split_secret(&scalars, 1, 3, secret_of(&f)).err() == Some(Error::SharingMinThreshold),
        "a random split with a threshold of 1");
    (wrong, all)
}
