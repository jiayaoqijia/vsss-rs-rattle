// Copyright 2026 The vsss-rs-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// A secret in five shares, any three of which give it back, with Feldman's commitments to check each share.

use vsss_rs::{Scalars, Share, feldman, shamir};
use word::U256;

mod valid;

fn main() {
    let scalars = Scalars::secp256k1();
    let field = scalars.field();
    // The secret is the first coefficient; the others would be random.
    let secret = field.element(U256::from_u64(0x5ec2e7));
    let coefficients = [secret, field.element(U256::from_u64(1234)), field.element(U256::from_u64(98765))];
    let (shares, commitments) =
        feldman::split_secret_with_coefficients_vartime(3, 5, &coefficients).expect("3 of 5 is valid");
    for share in &shares {
        let ok = feldman::verify_share_vartime(&commitments, share);
        println!("share {}: {:x}, checks: {}", field.number(share.identifier()).saturating_u64(),
            field.number(share.value()).saturating_u64(), ok);
    }
    let three = [shares[4], shares[0], shares[2]];
    let back = shamir::combine(&scalars, &three).expect("three valid shares");
    assert!(valid::combine_valid(&scalars, &three).is_ok());
    println!("shares 5, 1 and 3 give {:x}", field.number(back).saturating_u64());
    assert!(field.to_be_bytes(back) == field.to_be_bytes(secret));
    let two = [shares[1], shares[3]];
    let other = shamir::combine(&scalars, &two).expect("two valid shares");
    println!("shares 2 and 4 give {:x}, which is not the secret", field.number(other).saturating_u64());
    let wrong = Share::with_identifier_and_value(shares[1].identifier(), shares[3].value());
    println!("share 2 with the value of share 4 checks: {}", feldman::verify_share_vartime(&commitments, &wrong));
}
