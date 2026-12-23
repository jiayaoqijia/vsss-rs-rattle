# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**Each function computes what [`vsss_rs/specs/Lib.antt`](vsss_rs/specs/Lib.antt) defines**, for every input:

- `split_secret_with_coefficients` refuses a limit below the threshold, a threshold below 2, a number of
  coefficients other than the threshold and coefficients not below the order, and otherwise gives n shares, the i-th
  with identifier i + 1 and the value of the polynomial there.
- `combine` refuses numbers not below the order, fewer than 2 shares, an identifier 0 and a repeated identifier, and
  otherwise gives Lagrange's interpolation at 0 of the shares. With the theorem `combined`, that is the secret of every
  polynomial that the shares lie on and that has no more coefficients than there are shares.
- `commitments_vartime` gives `a G` for each coefficient `a`, on secp256k1, and `verify_share_vartime` says whether
  the identifier and the value aren't 0 and `y G` is `V0 + x V1 + x² V2 + …`, added from the left.

**Each of these functions gives `Ok` exactly when its definition of errors says none**, and otherwise the error that
the crate gives first: `split_error`, `combine_error` and `commit_error` in `vsss_rs/specs/Lib.antt`. `combines` in
`vsss_rs/specs/Lemmas/Lists.antt` shows that shares that are elements, two or more, with distinct identifiers other than 0,
have none.

**Three theorems**, in [`vsss_rs/specs/Lemmas`](vsss_rs/specs/Lemmas), over any prime:

- `combined`: distinct identifiers, and values that a polynomial gives there, interpolate to its value at 0.
- `hiding`: for distinct nonzero identifiers, any values and any secret, a polynomial with one more coefficient than
  there are identifiers gives exactly those values and that secret. So fewer shares than the threshold fit every
  secret alike.
- `feldman`: in a group of prime order with the laws of `Laws`, the check holds exactly when the value is the
  committed polynomial's at the identifier. `verify_share_vartime`'s second clause is this, for secp256k1. Like the
  crate, it also refuses a share whose value is 0, though such a share can lie on the polynomial.

**The functions never panic.** Those with contracts always end; `split_secret` and `split_secret_vartime` draw again
until a number is below the order, which ends with probability 1, and end the program if the system has no random
bytes.

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- No crate in this repository uses `unsafe` or calls foreign code; the package `getrandom`, copied from
  getrandom-rattle, makes the one system call. None sets `proved = False`, lists modules as `unproved` or adds an axiom.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Is secp256k1 a group, with the laws that `feldman` asks for? | Not proved here. It is well known, and `feldman` takes the laws as hypotheses |
| Are the shares and commitments the crate's? | Tested only, in 2,200 cases and 18 worked ones |
| Do `split_secret` and `split_secret_vartime` give shares of the secret? | No contract, since they draw random bytes. They call the functions with coefficients, which have one |
| Are the random coefficients uniform? | Not proved. Each is 32 bytes from the system, drawn again until it is below the order, as in the crate |
| Does the time depend on the secret? | Nothing is proved about time. Shamir's source has no secret branch; Feldman's has |
| Pedersen's sharing, other curves for Feldman, fields of 8 bits | Not here |
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

## What the proofs rest on

- **The definitions.** If they said something other than Shamir's and Feldman's schemes, the code would compute that,
  and the proofs would hold. Against that, the theorems say what the definitions give, and the vector test compares
  the code with the Rust crate.
- **The contracts.** A proof shows that the code does what they say, not that they say what you want.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions of the language**: what that form means, the logic, and the contracts of the standard library.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.
