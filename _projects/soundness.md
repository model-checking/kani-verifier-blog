---
title: Soundness and Trusted Computing Base
layout: project
summary: "State exactly what a successful Kani proof guarantees, and which components that guarantee depends on."
status: Ongoing
leads: 'None yet — <a href="#get-involved">looking for a lead</a>'
milestone: https://github.com/model-checking/kani/milestone/8
milestone_title: Soundness
---
## Overview

`VERIFICATION:- SUCCESSFUL` is a claim about every execution of a harness: none of them violates a
check Kani performed. That claim is conditional. It depends on assumptions, such as the bounds,
stubs and contracts a harness uses and the checks that were enabled, and on a set of components that
must all be correct for the claim to hold: the trusted computing base (TCB). This project writes
both down. It aims to give Kani a precise soundness statement, an explicit list of the components
it trusts, and a way to organize soundness work around them.

## Example

Kani cannot model inline assembly. This harness asserts something true, but Kani will not claim a
proof for it:

```rust
/// Returns 1 after a spin-loop hint written in assembly.
pub fn after_hint() -> u8 {
    unsafe { std::arch::asm!("nop") };
    1
}

#[kani::proof]
fn check_after_hint() {
    assert_eq!(after_hint(), 1);
}
```

```
$ cargo kani

Checking harness check_after_hint...

SUMMARY:
 ** 1 of 2 failed (1 undetermined)
Failed Checks: TerminatorKind::InlineAsm is not currently supported by Kani. Please post your example at https://github.com/model-checking/kani/issues/2
 File: "src/lib.rs", line 8, in after_hint

VERIFICATION:- FAILED
```

Kani does not skip code it cannot model. It inserts a check that fails if that code is reachable,
and reports the assertion it could not decide as `undetermined`. This is one rule a soundness
statement has to make explicit: missing support should cost you a proof, not give you a wrong one.
The rule has known exceptions. `global_asm!`, for instance, is ignored with a warning
([#316](https://github.com/model-checking/kani/issues/316)). Part of this project is listing every
such exception.

Source: [`examples/soundness/`](https://github.com/model-checking/kani-verifier-blog/tree/main/examples/soundness).

## Motivation

Users read a successful result as "there is no bug here", and for the checks Kani performed, within
the bounds it used, that is what it should mean. Today the conditions behind that reading are spread
across the Kani Book, issue threads and individual pages like the ones on this site: which checks
are on by default and which are opt-in, what an unwinding bound covers, which standard library
functions are replaced by models, and which kinds of undefined behavior Kani does not detect at all.

Soundness bugs are also spread across the whole pipeline, not concentrated in one place. Of the 51
open issues in the Soundness milestone as of December 2026, 17 are labeled as Kani compiler issues,
13 as CBMC issues, and others concern contracts, quantifiers and AutoHarness. Some examples:

- CBMC's floating-point model: `f64::sqrt` is not correctly rounded in the CBMC version bundled with
  Kani 0.68.0, so Kani proves false assertions about it
  ([#5247](https://github.com/model-checking/kani/issues/5247)).
- The solver: with `#[kani::solver(bitwuzla)]`, false assertions about checked arithmetic verify
  ([#5096](https://github.com/model-checking/kani/issues/5096)).
- The compiler's layout of types: a `#[repr(C)]` enum with data gets the wrong size, so pointer
  arithmetic reads the wrong element ([#5077](https://github.com/model-checking/kani/issues/5077)).
- Reporting: with `--output-format old`, a harness that hit its timeout is reported as a success
  ([#5170](https://github.com/model-checking/kani/issues/5170)).

The last example shows how wide the TCB is: even the code that turns CBMC's answer into the line you
read has to be right.

## The trusted computing base

A Kani proof depends on each of these components behaving as specified:

1. **The Rust compiler front end:** type checking, monomorphization, MIR construction, and the MIR
   optimizations that run before Kani sees the code.
2. **The Kani compiler:** translation from MIR to GOTO, type layouts, intrinsics, and the
   instrumentation that adds checks, stubs and contracts.
3. **Kani's library and models:** `kani::any` and `Arbitrary`, shadow memory for opt-in checks, and
   the [models of standard library functions](https://model-checking.github.io/kani/soundness.html#models-of-standard-library-functions)
   that replace real implementations.
4. **CBMC:** contract instrumentation, symbolic execution, the memory model, and the models of
   floating point and of the C library.
5. **The SAT or SMT solver** that decides the final formula.
6. **The Kani driver:** running each harness and interpreting CBMC's results.

On top of these sit the assumptions a harness adds: `kani::assume`, unwinding bounds, stubs, and
contracts used in place of the functions they describe.

## Goals

- Write a soundness statement that says exactly when a successful result implies that no checked
  property can be violated, and publish it in the Kani Book, building on its existing
  [Soundness](https://model-checking.github.io/kani/soundness.html) page.
- Document each TCB component: what it is trusted to do, how it is validated today (for example,
  Kani pins a CBMC version and runs CBMC's regression suite in CI), and its known gaps.
- Classify every soundness issue by the component it belongs to, so that the milestone shows where
  the risk is and how it changes over time.
- Make a run's assumptions visible in its output: the stubs applied, the contracts assumed, the
  bounds used, and any checks that were disabled.
- Check components independently of each other, for example with a
  [GOTO reference semantics and a second engine]({{ "/projects/verification-engines/" | relative_url }}),
  and by replaying counterexamples as real tests with
  [concrete playback]({{ "/projects/concrete-playback/" | relative_url }}).
- Shrink the list of undefined behavior Kani does not detect, such as aliasing violations
  ([#314](https://github.com/model-checking/kani/issues/314)), and move opt-in checks such as
  [uninitialized memory]({{ "/projects/uninit-checks/" | relative_url }}) and
  [valid values]({{ "/projects/valid-value-checks/" | relative_url }}) toward the default.

## Current Work

The [Soundness milestone](https://github.com/model-checking/kani/milestone/8) tracks individual
soundness issues, and the `[F] Soundness` label marks them across the repository. The Kani Book's
[Soundness](https://model-checking.github.io/kani/soundness.html) page documents the current checks
and caveats. The soundness statement and the TCB documentation described above are proposed work;
refer to the milestone for current status rather than this page.

## Resources

- [Soundness](https://model-checking.github.io/kani/soundness.html) in the Kani Book
- [Undefined Behaviour](https://model-checking.github.io/kani/undefined-behaviour.html) in the Kani Book
- [Rust feature support](https://model-checking.github.io/kani/rust-feature-support.html) in the Kani Book
- [Issues labeled `[F] Soundness`](https://github.com/model-checking/kani/issues?q=label%3A%22%5BF%5D+Soundness%22)
- [Soundness GitHub milestone](https://github.com/model-checking/kani/milestone/8)

## Get Involved

This project does not currently have a lead, and we would welcome one.

- If Kani reports success for code that has a bug it should have caught, file an issue with the
  `[F] Soundness` label. A false proof is the most serious kind of bug Kani can have.
- Help classify open soundness issues by the TCB component they belong to.
- Review the Kani Book's [Soundness](https://model-checking.github.io/kani/soundness.html) page and
  suggest what is missing.
- See [Contact]({{ "/contact/" | relative_url }}) for where to discuss, including if you would like to lead this effort.
