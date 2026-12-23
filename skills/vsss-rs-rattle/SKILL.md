---
name: vsss-rs-rattle
description: "Use vsss-rs-rattle, Shamir's and Feldman's secret sharing of the crate vsss-rs 6.0.1 with proofs, for Rattle. Use when Rattle code (.rt files) splits a secret into shares or combines them, checks shares against Feldman commitments, when porting Rust code that uses the `vsss-rs` crate, or when a proof has to say that shares give a secret back."
license: GPL-3.0-only
---

# vsss-rs-rattle

Shamir's secret sharing over the order of secp256k1 or P-256, and Feldman's commitments on secp256k1, with the names
of the Rust crate `vsss-rs` 6.0.1. Its contracts are proved, so your proofs can build on them.

Before you use it, know what it doesn't give:

- **Nothing is proved about time.** Shamir's code has no branch, early end or address that depends on secrets, in the
  source only. Feldman's code branches on the numbers it multiplies: every name there ends in `_vartime`.
- **Feldman's theorem takes the group laws of secp256k1 as hypotheses** (`specs.Laws`), since Rattle's curve code
  doesn't prove the group law. The contract without them speaks of the sum that the check computes.
- **`split_secret` and `feldman::split_secret_vartime` have no contract**, because they draw random bytes. Their
  shares are those of the `_with_coefficients` functions, which have one. To prove things about shares, call those.
- **A share whose value is 0 fails Feldman's check**, as in the crate, even when it lies on the polynomial.
- **Not here:** Pedersen's sharing, other curves for Feldman, fields of 8 bits, the crate's generic traits, other
  identifiers than 1, 2, …. This is research code that nobody has audited.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `vsss-rs-rattle`. If there is none, clone
   `https://github.com/jiayaoqijia/vsss-rs-rattle.git` beside the project. It has its own copy of getrandom-rattle's
   package `getrandom`.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "vsss_rs_rattle")
   local_path_override(module_name = "vsss_rs_rattle", path = "../vsss-rs-rattle")
   ```

3. Add `"@vsss_rs_rattle//vsss_rs"`, and `"@vsss_rs_rattle//field"` and `"@vsss_rs_rattle//word"` if the code names
   their types, to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`.

[`example`](../../example) is a whole program. Copy from it, since every build of the library checks it.

## Call it

```rattle
use vsss_rs::{Scalars, Share, feldman, shamir};
use word::U256;

let scalars = Scalars::secp256k1();                 // or Scalars::p256()
let field = scalars.field();
let secret = scalars.read(&key_bytes).unwrap();      // None if the 32 bytes aren't below the order
let shares = shamir::split_secret(&scalars, 3, 5, secret)?;
let back = shamir::combine(&scalars, &shares[..3])?; // Err for < 2 shares, an id 0, a repeated id
let (shares, commitments) = feldman::split_secret_vartime(3, 5, secret)?;
let ok: bool = feldman::verify_share_vartime(&commitments, &shares[0]);
```

Numbers are `field::Limbs` in Montgomery form: make them with `field.element(U256)` or `scalars.read`, and read
them with `field.number` or `field.to_be_bytes`. `field.is_same` asks that both are below the order, which a
contract has to show; comparing `to_be_bytes` asks nothing.

## Prove with it

A contract sees a number as its value below the order (`value p a`), and a share as `specs.Share` with
`identifier` and `value`. `Rattle.vsss_rs.specs` has the words:

| After | The fact is |
|:--|:--|
| `split_secret_with_coefficients(s, t, n, cs)` is `Ok(shares)` | `length shares ≡ n`, `length cs ≡ t`, `2 ≤ t ≤ n`, and share i has identifier `i + 1` and value `eval p (values p cs) (i + 1)` |
| `combine(s, shares)` is `Ok(v)` | `value p v ≡ interpolated p (ids p shares) (vals p shares)`; and for any `f` with `length f ≤ length shares` and `OnPolynomial p f shares`, `value p v ≡ eval p f 0` |
| `feldman::split_secret_with_coefficients_vartime(t, n, cs)` is `Ok((shares, c))` | the shares as above, and `points secp256k1 c ≡ commits secp256k1 G (values order cs)` |
| any of these, with `result` | `error_of result ≡ split_error p t n cs`, `combine_error p shares`, `commit_error cs` or `split_error order t n cs`: `none` exactly when it is `Ok`, else the error that code gives first |
| `feldman::verify_share_vartime(c, share)` | `true` ↔ the identifier and value aren't 0 and `y G` is `csum` of `c` at the identifier; given `Laws`, ↔ they aren't 0 and the value is `eval f` there |

`combines` (Rattle.vsss_rs.specs.Lemmas.Lists, as `combine_valid` in [`example`](../../example) cites it) gives `combine_error p shares ≡ none` for two or more shares that are
elements, with identifiers other than 0 and distinct, so `combine` is then `Ok`. The theorems `combined`, `hiding` (Rattle.vsss_rs.specs.Lemmas.Polynomials) and `feldman`
(Rattle.vsss_rs.specs.Lemmas.Feldman) state the scheme's facts over any prime: t shares give the secret, fewer fit
every secret, and Feldman's check is exact. To show `OnPolynomial` for shares that came from a split, use the split's
clause for each share.
