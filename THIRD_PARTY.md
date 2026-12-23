# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `vsss-rs`

[`vsss-rs`](https://github.com/mikelodder7/vsss-rs) 6.0.1 is copyright Michael Lodder, under the [Apache License
2.0](licenses/vsss-rs/LICENSE-APACHE) or the [MIT license](licenses/vsss-rs/LICENSE-MIT). The names of the functions
and errors in `vsss_rs/src`, the order of the checks in `combine` and the identifiers 1, 2, … are the crate's. The code
is new. `tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it.

## k256-rattle and evm-rattle

[k256-rattle](https://github.com/jiayaoqijia/k256-rattle), by the same author, under GPL-3.0. Its `word`, `field` and
`weierstrass` came from [evm-rattle](https://github.com/jiayaoqijia/evm-rattle/tree/bce29775f6f12dc9f1b207d9915d56b1e7da2fa7)
at commit `bce29775f6f12dc9f1b207d9915d56b1e7da2fa7`, by the same author, under GPL-3.0.

| Files here | From there | Changes |
|:--|:--|:--|
| `word` | `word` | None |
| `weierstrass` | `weierstrass` | None |
| `field` | `field` | `pick` and `select` in `src/limbs.rt` choose by a mask, and `reduced` and `sub` in `src/lib.rt` use them in place of a branch; `contains` is new; their proofs in `proofs/` |
| The constants of secp256k1 in `vsss_rs/src/feldman.rt` | `k256/src/points.rt` | None |

## subtle-rattle

The mask `a ^ (mask & (a ^ b))` of `pick`, and its lemma `select-64` in `field/proofs/Limbs.antt`, come from
[subtle-rattle](https://github.com/jiayaoqijia/subtle-rattle), by the same author, under GPL-3.0, which follows the Rust
crate [`subtle`](https://github.com/dalek-cryptography/subtle) by Isis Agora Lovecruft and Henry de Valence, under the
3-clause BSD license.

## getrandom-rattle

The package `getrandom`, with its specification and proofs, is a copy of the one in
[getrandom-rattle](https://github.com/jiayaoqijia/getrandom-rattle/tree/5a11e8b94711c11a9ac114ee1e27a3f9c3dd82d0) at
commit `5a11e8b94711c11a9ac114ee1e27a3f9c3dd82d0`, by the same author, under GPL-3.0, without changes. `split_secret`
draws its coefficients with it. getrandom-rattle follows the Rust crate
[`getrandom`](https://github.com/rust-random/getrandom) 0.4.4, copyright (c) 2018-2026 The rust-random Project
Developers and (c) 2014 The Rust Project Developers, under the [MIT](licenses/getrandom/LICENSE-MIT) or
[Apache-2.0](licenses/getrandom/LICENSE-APACHE) license: the names, the signatures, the error codes and the loop of
`fill_inner`.

## ahash-rattle

The layout of the pages, the benchmark's timing loop and the planted bugs' script follow
[ahash-rattle](https://github.com/jiayaoqijia/ahash-rattle), by the same author, under GPL-3.0.

## Standards

`vsss_rs/src/lib.rt`, `vsss_rs/src/feldman.rt` and `vsss_rs/specs/Lib.antt` have the curve, the order and the
generator of secp256k1 and the order of P-256 from
[SEC 2](https://www.secg.org/sec2-v2.pdf), version 2.0, by Certicom Research, and
[FIPS 186-5](https://csrc.nist.gov/pubs/fips/186-5/final).

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
