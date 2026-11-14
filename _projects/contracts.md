---
title: Code Contracts
layout: project
summary: "Function contracts, loop contracts, and decreases clauses, so proofs scale beyond bounded unwinding."
status: Experimental
leads: '<a href="https://github.com/feliperodri">@feliperodri</a>'
milestone: https://github.com/model-checking/kani/milestone/31
milestone_title: Contracts
---
## Overview

Code contracts let you state what a piece of code promises instead of letting Kani explore it
exhaustively. The project covers three related specification mechanisms:

- **Function contracts** (`-Z function-contracts`): `#[kani::requires]` and `#[kani::ensures]` state
  a function's precondition and postcondition, and `#[kani::modifies]` bounds the memory it writes.
  Once a `#[kani::proof_for_contract]` harness verifies the contract, callers can replace the
  function with it via `#[kani::stub_verified]`.
- **Loop contracts** (`-Z loop-contracts`): `#[kani::loop_invariant]` and `#[kani::loop_modifies]`
  abstract a loop into a non-loop block, so verification no longer depends on an unwinding bound.
- **Decreases clauses**: `#[kani::loop_decreases]` supplies a termination measure, turning a partial
  correctness proof into a total one.

## Example

All three mechanisms in one function. `sum_to` carries a function contract, and its loop carries an
invariant and a termination measure:

```rust
#[kani::requires(n <= 10_000)]
#[kani::ensures(|result| *result == n * (n + 1) / 2)]
pub fn sum_to(n: u32) -> u32 {
    let mut total = 0;
    let mut remaining = n;

    #[kani::loop_invariant(remaining <= n
        && total == n * (n + 1) / 2 - remaining * (remaining + 1) / 2)]
    #[kani::loop_decreases(remaining)]
    while remaining > 0 {
        total += remaining;
        remaining -= 1;
    }

    total
}

#[kani::proof_for_contract(sum_to)]
fn check_sum_to() {
    let n: u32 = kani::any();
    sum_to(n);
}
```

```
$ cargo kani -Z function-contracts -Z loop-contracts

SUMMARY:
 ** 0 of 289 failed (9 unreachable)

VERIFICATION:- SUCCESSFUL
```

The `n` here is fully symbolic up to 10,000. Without the loop invariant Kani would have to unwind the
loop that many times; with it, the loop is replaced by a single inductive argument and the harness
needs no unwinding bound at all. The `loop_decreases(remaining)` is what rules out the loop running
forever, so the postcondition is a total rather than partial guarantee.

Source: [`examples/contracts/`](https://github.com/model-checking/kani-verifier-blog/tree/main/examples/contracts).

## Motivation

Kani is a bounded model checker. By default it unwinds loops and recursive calls a finite number of
times, which bounds the size of the inputs it can reason about and therefore yields a *bounded
proof*. A loop over a `u64` counter, or a `gcd` call on 64-bit inputs, is already out of reach.

Contracts break that dependence on unwinding. A loop invariant replaces an unbounded number of
iterations with a single inductive argument, and a verified function contract replaces a callee's
body with its specification. Both turn a cost that grows with the input into a cost that depends
only on the size of the specification, which is what makes verifying real-world Rust tractable.
Contracts are also compositional: each function is verified once against its own contract and then
reused, so proofs do not have to be redone for every caller.

## Background

The design draws on established ideas in program verification:

- **Design by Contract**, introduced by Bertrand Meyer in Eiffel, is the source of the
  precondition/postcondition discipline that `requires` and `ensures` follow: a function's
  obligations to its callers, and its callers' obligations to it, are written down and checked.
- **Hoare logic** ([C. A. R. Hoare, *An Axiomatic Basis for Computer Programming*,
  1969](https://www.cs.cmu.edu/~crary/819-f09/Hoare69.pdf)) supplies the rule for loops. Establishing
  that an invariant holds on entry and is preserved by the body lets a loop be replaced by its
  invariant, which is exactly the transformation loop contracts perform.
- **Ranking functions** ([Robert Floyd, *Assigning Meaning to Programs*,
  1967](https://people.eecs.berkeley.edu/~necula/Papers/FloydMeaning.pdf)) give the termination
  argument behind decreases clauses: exhibit a measure that is bounded from below and strictly
  decreases on each iteration, and the loop must eventually exit.

The distinction in the last point matters for soundness. Invariants alone establish *partial*
correctness — properties hold *if* the loop terminates. A non-terminating loop can make an assertion
after it unreachable, so Kani will happily report success for a property that never actually runs.
A decreases clause rules that out.

## Goals

- Make contracts expressive enough for real Rust: generics, traits and trait objects, closures and
  function pointers, and the aliasing and ownership patterns that appear in the standard library.
- Make them trustworthy, by closing the gaps where a contract check can pass vacuously or where a
  `modifies` clause does not capture every write.
- Make them usable: clear errors instead of compiler panics, predictable attribute behavior, and
  diagnostics that say which part of a contract failed and why.
- Support quantified specifications ([`forall!` and `exists!`](https://model-checking.github.io/kani/reference/experimental/quantifiers.html)),
  which most non-trivial invariants over slices and collections need.
- Graduate the features from experimental to stable.

## Current Work

Function contracts, loop contracts, and decreases clauses are all experimental and gated behind
`-Z` flags. Active and completed work is tracked in the
[Contracts milestone](https://github.com/model-checking/kani/milestone/31); refer to it for current
status rather than this page.

Two limitations of decreases clauses are worth calling out, since both shape how the example above
had to be written. A measure must currently be a plain variable: arithmetic expressions such as
`n + 1 - i` are accepted but generate a check that fails, which is why the example counts a variable
down rather than up. And multi-dimensional (lexicographic) measures are accepted syntactically but
not yet processed correctly by the backend, so use a single integer measure for now.

## Resources

- [Contracts](https://model-checking.github.io/kani/reference/experimental/contracts.html) in the Kani Book
- [Loop Contracts](https://model-checking.github.io/kani/reference/experimental/loop-contracts.html) in the Kani Book
- [Quantifiers](https://model-checking.github.io/kani/reference/experimental/quantifiers.html) in the Kani Book
- [RFC 0009: Function Contracts](https://model-checking.github.io/kani/rfc/rfcs/0009-function-contracts.html)
- [RFC 0012: Loop Contracts](https://model-checking.github.io/kani/rfc/rfcs/0012-loop-contracts.html)
- [Feature request #2652: Function Contracts](https://github.com/model-checking/kani/issues/2652)
- [Contracts GitHub milestone](https://github.com/model-checking/kani/milestone/31)

## Get Involved

- Write contracts for your own code with `-Z function-contracts` and `-Z loop-contracts`, and report
  problems or ideas as [GitHub issues](https://github.com/model-checking/kani/issues).
- Pick up or comment on work in the [Contracts milestone](https://github.com/model-checking/kani/milestone/31).
- Read the [Kani developer documentation](https://model-checking.github.io/kani/dev-documentation.html) before contributing.
- See [Contact]({{ "/contact/" | relative_url }}) for where to discuss.
