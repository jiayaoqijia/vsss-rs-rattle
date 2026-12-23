# Security

**Don't use this library in production.** It is a research project, nobody has audited it, and only the newest commit on
`main` gets fixes.

**Nothing is proved about time.** Shamir's code makes no branch, early end or address that depends on the secret, the
coefficients or the values of shares: it branches on the number of shares, on the identifiers and on whether numbers
are below the order, which are public. That holds for the source, and whether the compiled code takes the same time
for every secret is neither proved nor measured. Feldman's code branches on the numbers that it multiplies, which
include the coefficients when the commitments are made, so its names end in `_vartime`.

**Feldman's theorem rests on the group laws of secp256k1,** which it takes as hypotheses, since Rattle's curve code
doesn't prove them.

## Report a bug

Please report security bugs [privately on GitHub](https://github.com/jiayaoqijia/vsss-rs-rattle/security/advisories/new),
and not in a public issue. Say which commit you used, and give the coefficients, the shares or the code that shows the
bug.

These count as security bugs:

- Undefined behaviour in a program that Rattle has verified, such as a read outside a slice.
- A result that breaks a function's contract, or shares, commitments or secrets that differ from the Rust crate's.
- A share that `verify_share_vartime` accepts but that isn't on the committed polynomial.
- A contract that is proved but says the wrong thing or too little, or a proof that rests on an axiom.

These are known, so they need no report:

- Differences in time between secrets in Feldman's code, and anything about the time of the compiled code.
- `split_secret` and `feldman::split_secret_vartime` have no contract, and the program ends if the system gives no
  random bytes.
- A program can end because it has no stack or heap left.

[RustSec](https://rustsec.org)'s advisory database has no advisory for the Rust crate `vsss-rs` (looked up on
2026-12-23).

Bugs in the compiler, the proof checker or the standard library belong to
[Rattle](https://github.com/anthropics/rattle).
