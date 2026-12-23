<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">vsss-rs-rattle</h1>

<p align="center">
  <strong>Shamir's and Feldman's secret sharing, with proofs that any t shares give the secret back</strong>
  <br />
  The Rust crate <a href="https://github.com/mikelodder7/vsss-rs"><code>vsss-rs</code></a> rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20vsss--rs%206.0.1-2%2C218%20cases-blue" alt="tested against vsss-rs 6.0.1: 2,218 cases" /></a>
  <a href="#what-the-proofs-rest-on"><img src="https://img.shields.io/badge/constant%20time-not%20proved-red" alt="constant time: not proved" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/mikelodder7/vsss-rs"><img src="https://img.shields.io/badge/port%20of-vsss--rs-dea584?logo=rust&amp;logoColor=white" alt="port of: vsss-rs" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and
> nobody has audited this code for security. The interface may change without notice.

> [!CAUTION]
> **Nothing is proved about time.** Shamir's code makes no branch, early end or address that depends on the secret,
> the coefficients or the values of shares: that holds for the source, and the time of the compiled code is neither
> proved nor measured. Feldman's code multiplies points with branches on the numbers, so its names end in `_vartime`.

> [!IMPORTANT]
> **Proved:** shares are the values of the polynomial at 1, 2, …; `combine` gives the Lagrange interpolation at 0 of
> the shares, and so the polynomial's secret from any shares that lie on a polynomial with no more coefficients than
> there are shares; fewer shares than the threshold fit every secret alike; and Feldman's check accepts a share
> exactly when it lies on the committed polynomial, **given the laws of the group of secp256k1 as hypotheses**, since
> Rattle's curve code doesn't prove the group law. Each function says exactly when it gives `Ok` and which error it
> gives otherwise, in the crate's order, so that any two or more shares with distinct identifiers other than 0
> combine to `Ok`. As in the crate, Feldman's check refuses a share whose value is 0, though such a share can lie on
> the polynomial. **Only tested:** that the shares, commitments and secrets are the
> crate's, in 2,218 cases. **Missing:** Pedersen's sharing, other curves for Feldman, fields of 8 bits, the crate's
> generic traits, and identifiers other than 1, 2, …. **Limits:** the random split has no contract, nothing is proved
> about time, and Feldman's check is about 2 times slower than the crate; see [Benchmarks](#benchmarks).

Shamir's secret sharing puts a secret into the constant term of a random polynomial of t coefficients over a prime
field, and gives each of n holders its value at one point. Any t values give the polynomial back, and so the secret,
while fewer than t fit every secret alike. Feldman's scheme adds a commitment `a G` to each coefficient on an elliptic
curve, so that each holder can check its share without learning the secret. This library has both, over the orders of
secp256k1 and P-256, with the names of the crate by Michael Lodder.

```rust
use vsss_rs::{Scalars, feldman, shamir};

let scalars = Scalars::secp256k1();
let shares = shamir::split_secret(&scalars, 3, 5, secret)?;     // any 3 of the 5 give it back
let back = shamir::combine(&scalars, &shares[1..4])?;
let (shares, commitments) = feldman::split_secret_vartime(3, 5, secret)?;
assert!(feldman::verify_share_vartime(&commitments, &shares[0]));
```

| Claim | Basis |
|:--|:--|
| `split_secret_with_coefficients` gives the polynomial's values at 1, …, n | **Proved** |
| `combine` gives the interpolation at 0, and the secret of any polynomial that its shares lie on and that has no more coefficients than there are shares | **Proved** |
| Fewer shares than the threshold fit every secret: for each, a polynomial gives exactly those shares | **Proved**, as a theorem |
| `combine` refuses fewer than 2 shares, an identifier 0, a repeated identifier and numbers not below the order | **Proved** |
| Feldman's commitments are `a G` of the coefficients, and the check is `y G = V0 + x V1 + x² V2 + …` | **Proved** |
| That check holds exactly when the share is the polynomial's value | **Proved**, with the group laws as hypotheses |
| Nothing reads or writes memory that it shouldn't, and no call panics | **Proved**, for every input |
| Shares, commitments and secrets are the crate's | **Tested**, 2,218 cases |
| Shamir's code takes the same time for every secret | **No claim**; the source has no secret branch |
| It is as fast as the Rust crate | Splits are faster; `combine` is 1.3 times slower, Feldman 2 times |

**Related work.** The crate's [README](https://github.com/mikelodder7/vsss-rs) lists its audits and other schemes.
Shamir's scheme is from "How to share a secret" (1979), and Feldman's from "A practical scheme for non-interactive
verifiable secret sharing" (1987).

## Features

- **Shamir's sharing of `vsss-rs` 6.0.1**, over the order of secp256k1 or of P-256: `split_secret` with coefficients
  drawn from the system, `split_secret_with_coefficients` with coefficients that the program gives, and `combine`,
  with the crate's errors.
- **Feldman's sharing on secp256k1**: `split_secret_vartime` and `split_secret_with_coefficients_vartime` with their
  commitments, and `verify_share_vartime`.
- **Proved from a definition** of polynomials, Lagrange's interpolation and Feldman's sum, with the theorems that make
  the scheme work: t shares give the secret, fewer fit every secret, and the check accepts exactly the true shares.
- **No `unsafe`.**

## Quickstart

You need x86-64 Linux, gcc, Python 3, Rust and [Bazelisk](https://bazel.build/install/bazelisk), installed as `bazel`.
Rattle has no package manager and no binary release, so build its compiler from source first. That takes four to six
hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more. Then, from a folder that has the checkout `rattle` built in it:

```bash
git clone https://github.com/jiayaoqijia/vsss-rs-rattle.git
cd vsss-rs-rattle

# Check every proof, and run the example
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, and replay them with the proved program
(cd tests/oracle && cargo run --release -- ../vectors/vsss.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/vsss.txt

# Time it, here and in Rust
bazel run //bench
(cd bench/rust && cargo run --release)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. The contracts rest on a
definition of polynomials over a prime field, [`vsss_rs/specs/Lib.antt`](vsss_rs/specs/Lib.antt). These are its main
parts:

```
-- A polynomial by its coefficients, the constant first, at x
eval p (c ∷ cs) x = plus p c (times p x (eval p cs x))

-- Lagrange's basis at 0 for the i-th identifier: the product of the others over the product of their differences
basis p xs i = over p (product p 1 (without xs i)) (product p 1 (differences p (get_or xs i 0) (without xs i)))
interpolated p xs ys = sum_to p (length xs) λ i. times p (get_or ys i 0) (basis p xs i)

-- What Feldman's check adds up at x: V0 + x V1 + x² V2 + …, from the left, as code adds it
csum C n acc (V ∷ Vs) x pw = csum C n (add C acc (multiple C 256 pw V)) Vs x (times n pw x)
```

```mermaid
flowchart LR
    src["<b>vsss_rs/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>vsss_rs/specs</b><br/>polynomials and theorems"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>vsss_rs/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

A contract sees a number of the field as its value below the order, and a share as `specs.Share`, its identifier and
value.

| Function | Promise |
|:--|:--|
| `shamir::split_secret_with_coefficients` | `Err` exactly as `split_error` gives it: `InvalidShareElement` for a coefficient not below the order, then `SharingLimitLessThanThreshold` for n < t, `SharingMinThreshold` for t < 2, `InvalidSizeRequest` for other than t coefficients. On `Ok`: n shares, the i-th with identifier i + 1 and value `eval` of the coefficients there, all below the order; t coefficients, 2 ≤ t ≤ n |
| `shamir::combine` | `Err` exactly as `combine_error` gives it: `InvalidShareElement` for a number not below the order, then `SharingMinThreshold` for fewer than 2 shares, `SharingInvalidIdentifier` for an identifier 0, `SharingDuplicateIdentifier` for one twice. On `Ok`: `interpolated` of the identifiers and values, below the order; and `eval f 0` for every `f` that the shares lie on and that has no more coefficients than there are shares |
| `feldman::commitments_vartime` | `Err(InvalidShareElement)` exactly when a coefficient isn't below the order; else `multiple C 256 a G` of each coefficient `a` |
| `feldman::split_secret_with_coefficients_vartime` | The errors of `split_error`, and on `Ok` the shares as above, and commitments `multiple C 256 a G` of each coefficient `a` |
| `feldman::verify_share_vartime` | `true` exactly when the identifier and value aren't 0 and `y G` is `csum` of the commitments at the identifier; and, under the group laws, exactly when they aren't 0 and the value is `eval f` at the identifier, for the `f` that was committed |
| `Scalars::secp256k1`, `Scalars::p256` | The orders of the two curves, proved prime |

Four theorems carry the scheme, three of them in [`vsss_rs/specs/Lemmas`](vsss_rs/specs/Lemmas):

- **`combined`**: over a prime field, for distinct identifiers below the order and values that a polynomial `f` gives
  there, with no more coefficients than identifiers, `interpolated` is `eval f 0`. The proof divides by `x − a` for
  each root and shows that a polynomial with more distinct roots than coefficients is 0.
- **`hiding`**: for distinct nonzero identifiers, any values and any secret `s`, there is a polynomial with one
  coefficient more than there are identifiers, which is `s` at 0 and gives exactly those values. So t − 1 shares fit
  every secret alike.
- **`combines`** (in `vsss_rs/specs/Lemmas/Lists.antt`): shares that are elements, two or more, with identifiers other
  than 0 and distinct, have no `combine_error`, so `combine` gives `Ok`. With `combined`, any t shares that `split`
  made give the secret back.
- **`feldman`**: in a group with the laws of `Laws` (sums and multiples of `a G` add and multiply their numbers modulo
  the order, and `a G` differs for each `a` below it), `y G` equals the check's sum exactly when `y` is `eval f x`.

**The group laws are hypotheses, not facts.** Rattle's `weierstrass` proves that points stay on the curve and that
`mul` computes `multiple`, but not that the curve is a group, which is well known and not proved here. `feldman` takes
the laws as an argument, so it says: if they hold for secp256k1's generator, as they do, the check is exact.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definitions and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. Compare [`Lib.antt`](vsss_rs/specs/Lib.antt) with the crate's `shamir.rs` and `set.rs`.
- **The group laws** of secp256k1, for Feldman's theorem, as above.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.
- **The system's random bytes**, for `split_secret`: it has no contract, and draws from the package `getrandom`, a
  copy of [getrandom-rattle](https://github.com/jiayaoqijia/getrandom-rattle)'s.

**Nothing is proved about time.** A program can still end because it has no stack or heap left.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones:

| Part | Code | Contracts and specification | Proofs |
|:--|--:|--:|--:|
| `vsss_rs` | 354 | 222 | 1,210 |
| `field`, `weierstrass` and `word`, copied | 718 and more | 246 and more | 2,657 and more |

The proofs of `vsss_rs` are mostly the three theorems: synthetic division and the vanishing of a polynomial with too
many roots, Lagrange's basis as a product of polynomials, and the left sum of Feldman's check. The rest are loop
invariants for Horner's rule, the double loop that finds repeated identifiers, the two loops of the interpolation and
the loop of the check, with short answers for each step. `field` gained a choice by a mask, so that its subtraction
and reduction have no branch.

## Design

A split takes t coefficients, the secret first, and evaluates them by Horner's rule at 1, 2, …, n, in Montgomery form
over the order of the curve. `combine` checks the shares as the crate does, then adds for each share its value times
the product of the other identifiers over the product of their differences, with one inversion by Fermat's little
theorem per share. Feldman's commitments are `a G` for each coefficient, in Jacobian coordinates; the check adds
`xʲ Vⱼ` for each commitment and compares the sum with `y G`.

### What differs from the crate

- The crate is generic over its traits for fields, groups and shares, with arrays, vectors and `GenericArray`s. Here
  there is one share type of two numbers of 256 bits, the orders of two curves, and vectors.
- Identifiers are 1, 2, …, n, the crate's default. Its other generators of identifiers aren't here.
- `split_secret` takes the `Scalars` and draws from the system, where the crate takes a generator of random numbers.
  `split_secret_with_coefficients` stands for the crate's `Polynomial::fill` and `split_secret` with a given polynomial.
- Feldman's commitments are on secp256k1 only, with its usual generator, and the generator isn't kept in the set.
- `verify_share_vartime` gives a `bool` where the crate gives `Result<(), Error>`.

## API

| Part | Available |
|:--|:--|
| `Scalars` | `secp256k1`, `p256`, `field`, `read` |
| `Share` | `with_identifier_and_value`, `identifier`, `value` |
| `shamir` | `split_secret`, `split_secret_with_coefficients`, `random_coefficients`, `combine`, `evaluate` |
| `feldman` | `split_secret_vartime`, `split_secret_with_coefficients_vartime`, `commitments_vartime`, `verify_share_vartime`, `Commitments` with `len` and `coordinates` |
| `Error` | `InvalidShareElement`, `SharingMinThreshold`, `SharingLimitLessThanThreshold`, `SharingInvalidIdentifier`, `SharingDuplicateIdentifier`, `InvalidSizeRequest` |

### What is missing

- Pedersen's sharing, with blinders and a second generator.
- Feldman's commitments on other curves, and with another generator.
- Fields of 8 bits (`Gf256`) and of other primes, the crate's traits, `GenericArray` and array sets, and serde.
- Other generators of identifiers, and `split_secret` with a generator of random numbers that the program gives.

## Use it with an AI model

[`skills/vsss-rs-rattle`](skills/vsss-rs-rattle/SKILL.md) is a skill for Claude Code and other tools that read
[Agent Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function
promises, what the library doesn't promise, and how to use the contracts in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/vsss-rs-rattle
/plugin install vsss-rs-rattle@vsss-rs-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/vsss-rs-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Split a key of 32 bytes into five shares, three of which give it back, and prove that combining three gives it.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`vsss_rs/src`](vsss_rs/src) | The code, with its contracts |
| [`vsss_rs/specs`](vsss_rs/specs) | Polynomials, the interpolation, Feldman's sum, and in `specs/Lemmas` the theorems, which other crates import as `Rattle.vsss_rs.specs.Lemmas.NAME` |
| [`vsss_rs/proofs`](vsss_rs/proofs) | The proofs |
| [`field`](field), [`weierstrass`](weierstrass), [`word`](word) | Numbers modulo a prime, points of a curve, words of 256 bits, with their proofs |
| [`getrandom`](getrandom) | Random bytes from Linux, with proofs: a copy of getrandom-rattle's package |
| [`example`](example) | A small program, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crate |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program computes 2,200 cases and compares each with what the Rust crate 6.0.1 gives. In 2,000, on both
curves, the crate fills a polynomial of 2 to 7 coefficients from a seeded generator and splits it into up to 4 more
shares than the threshold: the port splits the same coefficients and must give the same shares, byte for byte, then
combines the crate's shares, as many as the threshold or more and in a random order, and must give the crate's secret,
and one share fewer must not give it. In 200, on secp256k1, the port's Feldman commitments must be the crate's, in its
compressed form, each share must pass the check, and each share with its value plus 1 must fail it as in the crate.

The same program checks 18 cases worked by hand: 5 + 3x + 2x² gives 10, 19 and 32, any three of its shares give 5,
two give 1, each of the crate's errors, and random splits on both curves. The [quickstart](#quickstart) has the
commands.

<details>
<summary><b>Nineteen planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time. For each,
the build's log shows a contract goal that stays open:

- Horner's rule multiplies the sum by itself, not by x
- `split` gives identifiers from 2
- `split` takes a threshold of 1
- `validate` doesn't compare neighbours, so a repeated identifier next to itself passes
- the interpolation's denominator has the differences the other way round
- the interpolation's numerator multiplies by the share's own identifier
- `elements` checks only the last coefficient
- `inside` checks the identifiers and not the values
- `pick` xors from the wrong number
- `select` makes the mask of the other flag
- the commitments are made to the coefficients in reverse
- Feldman's check takes powers of the value, not of the identifier
- Feldman's check compares `y G` with itself
- `same_point` says that infinity isn't infinity
- `combine_in` always gives an error
- `split_secret_in` always gives an error
- `commitments_vartime` always gives an error
- `validate` refuses two shares
- `validate` gives `SharingInvalidIdentifier` for a repeated identifier

Where a hand-written answer no longer fitted a bug, the bug was planted again with that answer removed, so that the
log shows the goal itself. The code without bugs built again afterwards, with exit status 0.

</details>

## Benchmarks

The lower the better. `Rust` is `vsss-rs` 6.0.1 with `k256` 0.14.0, built by rustc 1.97 with LTO, and the last column
has AVX2 for the whole program. All are on secp256k1.

| What | This crate | Rust | Rust with AVX2 |
|:--|--:|--:|--:|
| split, 2 of 3 | 445 ns | 623 ns | 917 ns |
| split, 3 of 5 | 879 ns | 2.03 µs | 1.36 µs |
| split, 10 of 20 | 8.35 µs | 18.4 µs | 18.1 µs |
| `combine`, 2 shares | 22.5 µs | 15.9 µs | 15.6 µs |
| `combine`, 3 shares | 33.1 µs | 24.3 µs | 23.8 µs |
| `combine`, 10 shares | 112 µs | 89.2 µs | 88.5 µs |
| Feldman split, 2 of 3 | 262 µs | 249 µs | 130 µs |
| Feldman split, 3 of 5 | 717 µs | 379 µs | 195 µs |
| Feldman check, threshold 2 | 354 µs | 250 µs | 130 µs |
| Feldman check, threshold 3 | 773 µs | 376 µs | 195 µs |

**Splits are faster than the crate's, `combine` is about 1.3 times slower, and Feldman's code about 2 times slower
than the crate's, and up to 4 times slower than with AVX2.** The crate's split also draws its coefficients from a
ChaCha8 generator, which the port's doesn't. Both invert once per share in `combine`. For points, `k256` has code
written for its one curve, while `weierstrass` serves any curve of the form y² = x³ + ax + b, doubling and adding
one bit at a time. Where the time goes isn't measured.

These are the best of 9 runs, on a shared cloud machine that was busy (Intel Xeon at 2.2 GHz), so small
differences mean little. `bazel run //bench` and `cargo run --release` in `bench/rust` time the same source.

## FAQ

### Can I keep a real key in it?

Not yet. Nobody has audited this code, and nothing is proved about time. Feldman's code branches on the numbers that
it multiplies, which include the secret's coefficients when the commitments are made.

### Why do the theorems not prove that the curve is a group?

That is a large proof of its own, and Rattle's curve code leaves it out. Feldman's theorem asks for the laws it needs
as an argument, so it is honest about the gap, and it holds for any group that has them.

### Why are the identifiers 1, 2, …?

They are the crate's default, and the proofs use that each is nonzero and distinct. `combine` takes any identifiers,
and checks both.

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `vsss-rs` there.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //vsss_rs:vsss_rs.dev` is faster than a build and lists the
goals that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug in it, please report it
[privately](https://github.com/jiayaoqijia/vsss-rs-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

vsss-rs-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study, change
and share it. If you distribute a program that contains it, that program has to be under a compatible license, with
its source.

The interface follows [`vsss-rs`](https://github.com/mikelodder7/vsss-rs) by Michael Lodder, under the MIT license or
the Apache License 2.0, whose texts are in [`licenses/vsss-rs`](licenses/vsss-rs). He has no part in this port.
[THIRD_PARTY.md](THIRD_PARTY.md) says what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
