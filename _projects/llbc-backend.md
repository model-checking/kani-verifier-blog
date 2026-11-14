---
title: LLBC Backend
layout: project
summary: "Translate Rust to LLBC with <code>-Z lean</code>, so Kani harnesses can feed interactive theorem provers."
status: Experimental
leads: 'None yet — <a href="#get-involved">looking for a lead</a>'
milestone: https://github.com/model-checking/kani/milestone/34
milestone_title: Charon front end (LLBC)
---
## Overview

Kani's usual pipeline compiles Rust to a goto program and discharges it with CBMC. The LLBC backend,
enabled with `-Z lean`, is a second path: it translates Rust to LLBC (Low-Level Borrow Calculus), the
intermediate representation consumed by [Charon](https://github.com/AeneasVerif/charon)'s downstream
tools. From there [Aeneas](https://github.com/AeneasVerif/aeneas) can produce a functional model in
[Lean](https://lean-lang.org/), where properties are proved interactively.

In other words, this project lets Kani act as a front end for a proof assistant rather than only for
a model checker.

## Example

A function with no CBMC-specific machinery, aimed at translation rather than at a bounded proof:

```rust
pub fn max_of(a: u32, b: u32) -> u32 {
    if a > b { a } else { b }
}

#[kani::proof]
fn check_max_of() {
    let a: u32 = kani::any();
    let b: u32 = kani::any();
    let m = max_of(a, b);
    assert!(m >= a && m >= b);
}
```

```
$ cargo kani -Z lean --print-llbc
```

With `-Z lean`, Kani stops after code generation rather than handing a goto program to CBMC, and
emits LLBC instead. The same harness that would otherwise be model-checked becomes the entry point
for a Lean model produced by Aeneas.

**This example cannot be run with a released Kani.** The LLBC backend is a compile-time Cargo feature
of `kani-compiler` (`llbc`), and it is not in the default feature set, so the published binaries do
not contain it — passing `-Z lean` to Kani 0.68.0 fails with
`invalid value 'llbc' for '--backend <BACKEND>'`. Trying it requires building Kani from source with
`--features llbc` and the `charon` submodule checked out, as upstream's own
`scripts/kani-llbc-regression.sh` does. This is the one project on this site whose example is not
covered by our CI for that reason.

Source: [`examples/llbc-backend/`](https://github.com/model-checking/kani-verifier-blog/tree/main/examples/llbc-backend).

## Motivation

Bounded model checking is automatic, which is its great virtue: you write a harness and get an
answer without guiding a prover. That automation has a price. A bounded proof holds up to some depth,
and some properties — a generic data structure's invariant, a recursive algorithm's correctness for
all inputs — are not naturally expressible that way no matter how the bound is tuned.
[Contracts]({{ "/projects/contracts/" | relative_url }}) push that boundary outward, but do not
remove it.

Interactive theorem proving has the opposite tradeoff: unbounded and fully general, at the cost of
human effort. The two approaches are complements, and the expensive part of using both has
traditionally been the front end — getting real Rust, with its traits, generics, and borrows, into
the prover's language at all.

Kani already does that work for CBMC. Emitting LLBC instead reuses the same frontend, the same
harness conventions, and the same understanding of MIR, so a user can take one body of Rust toward
either an automatic bounded proof or an interactive unbounded one.

## Goals

- Widen the set of Rust constructs that translate rather than abort. Generic functions with trait
  bounds and uses of `const` items are the current blockers.
- Produce LLBC that Charon and Aeneas actually accept. Translating successfully is not sufficient;
  the output has to be valid input downstream, which is a stricter bar.
- Translate MIR before `rustc`'s optimizations, and handle promoted MIR, so the resulting models
  reflect the program as written and are not cluttered with artifacts such as drop flags.
- Translate a crate's generic items even when no proof harness mentions them, so libraries can be
  modeled as libraries.
- Keep the pinned Charon version current and compatible with Aeneas releases, which is why the
  milestone also carries an automated update job.
- Connect the two halves: use a Lean proof of a generic invariant from within Kani harnesses.

## Current Work

The backend is experimental and enabled with `-Z lean`. The milestone serves two purposes: tracking
active work on the backend and the Charon pin, and acting as a chronological archive of the work
since the backend was first added, so the history is visible in one place. The feature surface lives
in `kani-compiler/src/codegen_aeneas_llbc/`, the `charon` submodule, and `tests/llbc/`.

Active and completed work is tracked in the
[Charon front end milestone](https://github.com/model-checking/kani/milestone/34), with follow-ups
from the original implementation in [#3585](https://github.com/model-checking/kani/issues/3585) and
remaining translation gaps in [#4885](https://github.com/model-checking/kani/issues/4885). Refer to
those for current status rather than this page.

## Resources

- [Charon](https://github.com/AeneasVerif/charon) and [Aeneas](https://github.com/AeneasVerif/aeneas)
- [The Lean theorem prover](https://lean-lang.org/)
- [PR #3514: Add an LLBC backend](https://github.com/model-checking/kani/pull/3514), the original implementation
- [Tracking issue #3585: Follow-ups on the LLBC backend](https://github.com/model-checking/kani/issues/3585)
- [Issue #4885: Constructs that still abort translation](https://github.com/model-checking/kani/issues/4885)
- [Charon front end GitHub milestone](https://github.com/model-checking/kani/milestone/34)

## Get Involved

This project does not currently have a lead, and we would welcome one. It is the most
research-adjacent effort on this site and suits someone interested in semantics, borrow-checking, or
Lean — and it is necessarily collaborative, since the downstream tools are developed by the
[Aeneas](https://github.com/AeneasVerif) project rather than by Kani.

- Try `-Z lean` on your crate and report constructs that abort translation, or LLBC that Charon or
  Aeneas rejects, as [GitHub issues](https://github.com/model-checking/kani/issues).
- Pick up or comment on work in the [Charon front end milestone](https://github.com/model-checking/kani/milestone/34).
- Read the [Kani developer documentation](https://model-checking.github.io/kani/dev-documentation.html) before contributing.
- See [Contact]({{ "/contact/" | relative_url }}) for where to discuss, including if you would like to lead this effort.
