---
title: Verification Engines
layout: project
summary: "Faster and more capable engines behind Kani: a specified GOTO language, a portfolio of verification back ends, and unbounded verification."
status: Research
leads: 'None yet — <a href="#get-involved">looking for a lead</a>'
milestone: https://github.com/model-checking/kani/milestone/26
milestone_title: Extend the Capabilities of GOTO Verification Engines
---
## Overview

Kani compiles each harness to GOTO, the intermediate language of the
[CBMC](https://github.com/diffblue/cbmc) model checker. CBMC then decides the harness: it unrolls the
program into a single formula by symbolic execution and asks a SAT solver whether any input violates
a check. Everything after code generation therefore depends on one engine. This project brings
together three efforts on that part of the pipeline:

- **More capable engines.** Improve the algorithms that decide GOTO programs, so that more harnesses
  finish and more can be verified without loop bounds.
- **A portfolio of engines.** Let Kani hand a harness to more than one engine, starting with
  [ESBMC](https://github.com/esbmc/esbmc), and let users pick one per harness or run several and take
  the first answer.
- **A specified GOTO language.** Write down GOTO's syntax and semantics, and build a reference
  evaluator and a back-to-back testing tool that check an engine's results against that
  specification.

## Example

Today, the choice Kani exposes is which SAT solver CBMC uses. These two harnesses check the same
property, a shift-and-add multiplier against `*`, with two different solvers:

```rust
/// Multiplies two 8-bit values with shifts and additions.
pub fn mul_shift_add(a: u8, b: u8) -> u16 {
    let mut acc: u16 = 0;
    for i in 0..8 {
        if (b >> i) & 1 == 1 {
            acc += (a as u16) << i;
        }
    }
    acc
}

#[kani::proof]
#[kani::unwind(9)]
#[kani::solver(minisat)]
fn check_mul_minisat() {
    let (a, b): (u8, u8) = (kani::any(), kani::any());
    assert_eq!(mul_shift_add(a, b), a as u16 * b as u16);
}

#[kani::proof]
#[kani::unwind(9)]
#[kani::solver(cadical)]
fn check_mul_cadical() {
    let (a, b): (u8, u8) = (kani::any(), kani::any());
    assert_eq!(mul_shift_add(a, b), a as u16 * b as u16);
}
```

```
$ cargo kani

Checking harness check_mul_cadical...
Solving with CaDiCaL 3.0.0

SUMMARY:
 ** 0 of 35 failed (1 unreachable)

VERIFICATION:- SUCCESSFUL
Verification Time: 2.664824s

Checking harness check_mul_minisat...
Solving with MiniSAT 2.2.1 with simplifier

SUMMARY:
 ** 0 of 35 failed (1 unreachable)

VERIFICATION:- SUCCESSFUL
Verification Time: 11.448393s

Complete - 2 successfully verified harnesses, 0 failures, 2 total.
```

Both prove the multiplier correct for all 65,536 input pairs, but one solver took about four times
as long as the other on the same formula. Times will differ on your machine. Widen the inputs to
`u16` and, on our machine, verification did not finish within ten minutes. Choosing a solver only
changes how the formula is solved. This project is about the steps before that: how the formula is
built, and whether a different engine would build a better one.

Source: [`examples/verification-engines/`](https://github.com/model-checking/kani-verifier-blog/tree/main/examples/verification-engines).

## Motivation

New users meet the limits of the engine early, as a harness that runs out of time or memory, and
existing users meet them as soon as they try larger functions or stronger properties. The open
issues read like a list of everyday Rust: searching and splitting strings
([#2001](https://github.com/model-checking/kani/issues/2001),
[#2302](https://github.com/model-checking/kani/issues/2302)), `<[u8]>::contains` failing to converge
even on concrete data ([#4779](https://github.com/model-checking/kani/issues/4779)), and dropping an
`Arc` around an empty `Vec` ([#5173](https://github.com/model-checking/kani/issues/5173)).

A single engine is also a single point of failure. Different engines use different symbolic
execution strategies, memory models and solver encodings, so a harness that one cannot finish may be
easy for another, and two engines that agree give more confidence than one. The
[Verify Rust Std Lib](https://github.com/model-checking/verify-rust-std) project already runs ESBMC
on its contracts in CI, and [#4773](https://github.com/model-checking/kani/issues/4773) proposes
making ESBMC a Kani back end.

Finally, GOTO has no standalone specification. Building a new feature has often meant reverse
engineering what CBMC does, and features have behaved in hard-to-predict, sometimes unsound ways. A
reference semantics, with an evaluator that can replay a trace against it, gives every engine
something to be checked against. It also supports the
[soundness work]({{ "/projects/soundness/" | relative_url }}): each engine is part of Kani's trusted
computing base.

## Goals

- Specify the abstract syntax, typing rules and semantics of GOTO programs and traces
  ([#2071](https://github.com/model-checking/kani/issues/2071),
  [#2072](https://github.com/model-checking/kani/issues/2072),
  [#2073](https://github.com/model-checking/kani/issues/2073)), and publish the specification
  ([#2081](https://github.com/model-checking/kani/issues/2081)).
- Build a reference evaluator that validates a trace against a GOTO model
  ([#2077](https://github.com/model-checking/kani/issues/2077)), and a back-to-back testing tool that
  uses it to check an engine's interpretation of a program
  ([#2078](https://github.com/model-checking/kani/issues/2078)).
- Add ESBMC as a verification back end behind an unstable option
  ([#4773](https://github.com/model-checking/kani/issues/4773)), then let users choose an engine per
  harness or run several in parallel.
- Bring at least one alternative algorithm to GOTO programs, such as backward symbolic execution,
  predicate abstraction or a CEGAR loop, with the target of solving half of the benchmarks in the
  performance regression suite that are unsolvable today.
- Support unbounded verification of array-manipulating programs, through a Constrained Horn Clause
  engine, an existing unbounded verifier, or
  [function and loop contracts]({{ "/projects/contracts/" | relative_url }}).

## Current Work

Much of this work is early. GOTO binary serialization is done, and the ESBMC back end has a proof
of concept and an RFC draft linked from [#4773](https://github.com/model-checking/kani/issues/4773).
The ESBMC work, the specification and evaluator tasks, and the performance problems that point at
the engine are all tracked in the
[GOTO verification engines milestone](https://github.com/model-checking/kani/milestone/26); refer to
it for current status rather than this page.

## Resources

- [`kani::solver`](https://model-checking.github.io/kani/reference/attributes.html#kanisolversolver) in the Kani Book
- [CBMC](https://github.com/diffblue/cbmc) and [ESBMC](https://github.com/esbmc/esbmc)
- [Issue #4773: Add ESBMC as a verification backend](https://github.com/model-checking/kani/issues/4773)
- [GOTO verification engines GitHub milestone](https://github.com/model-checking/kani/milestone/26)

## Get Involved

This project does not currently have a lead, and we would welcome one, especially from someone with
a background in model checking or SMT.

- Report harnesses that time out or run out of memory as
  [GitHub issues](https://github.com/model-checking/kani/issues). A small harness that fails to finish
  is a useful benchmark.
- Try your harnesses with different `#[kani::solver]` settings and share what you find.
- Pick up or comment on work in the [GOTO verification engines milestone](https://github.com/model-checking/kani/milestone/26).
- See [Contact]({{ "/contact/" | relative_url }}) for where to discuss, including if you would like to lead this effort.
