---
title: Proof Caching
layout: project
summary: "Reuse work across runs so that re-running a proof after a small edit is fast."
status: Ongoing
leads: 'None yet — <a href="#get-involved">looking for a lead</a>'
milestone: https://github.com/model-checking/kani/milestone/29
milestone_title: Proof Caching
---
## Overview

Proof caching is about making Kani responsive by reusing artifacts from previous runs that an edit
could not have invalidated. Unlike most projects on this site it is not a user-facing feature with
its own flag — there is nothing to enable. It is the ongoing work of ensuring that when you change
one function and re-run Kani, you pay for that change and not for the whole crate.

## Example

There is no flag to show here, so the example is a sequence of runs over one ordinary harness:

```rust
pub fn checked_mid(a: u32, b: u32) -> u32 {
    a + (b - a) / 2
}

#[kani::proof]
fn check_checked_mid() {
    let a: u32 = kani::any();
    let b: u32 = kani::any_where(|v: &u32| *v >= a);
    let m = checked_mid(a, b);
    assert!(m >= a && m <= b, "midpoint lies within the range");
}
```

```
$ cargo clean && cargo kani
   Compiling proof-caching-example v0.1.0
    Finished `dev` profile in 0.25s
Checking harness check_checked_mid...
VERIFICATION:- SUCCESSFUL

$ cargo kani                      # no edits
    Finished `dev` profile in 0.01s
Checking harness check_checked_mid...
VERIFICATION:- SUCCESSFUL

$ cargo kani                      # after editing only a comment
   Compiling proof-caching-example v0.1.0
    Finished `dev` profile in 0.08s
Checking harness check_checked_mid...
VERIFICATION:- SUCCESSFUL
```

The second run has no `Compiling` line: the build was reused and only verification ran. That is
caching working, and it is the difference you feel on every turn of a proof-debugging loop.

The third run is the interesting one. Changing a comment cannot change the generated code, yet the
crate is rebuilt anyway, because invalidation is currently keyed at a coarser granularity than the
code that actually matters. Deciding exactly when a rebuild is *required* — including when Kani's own
options or version change — is most of the remaining work in this project. Note that elapsed times
are machine-specific and this crate is tiny; the presence or absence of the `Compiling` line is the
part that generalizes.

Source: [`examples/proof-caching/`](https://github.com/model-checking/kani-verifier-blog/tree/main/examples/proof-caching).

## Motivation

Verification is an iterative loop. You write a harness, run Kani, look at a failure, adjust an
assumption or a contract, and run it again. That loop may run dozens of times before a proof is
right, so the time between "run" and "answer" is what the tool actually feels like to use.

Early versions of Kani rebuilt everything on every invocation, which put a fixed cost on each turn
of that loop regardless of how small the edit was. Removing that cost is what this project is for.
Caching also compounds with the other projects here: the cheaper a re-run is, the more practical it
becomes to verify a whole crate at once, as [AutoHarness]({{ "/projects/autoharness/" | relative_url }})
encourages.

## Goals

The hard part of caching is not reuse but *invalidation*, and here invalidation is a soundness
concern rather than a performance one. A stale artifact does not make Kani slow; it makes Kani report
a result for code that is no longer the code you wrote. Every goal below is in service of getting
that right:

- Invalidate the cache when the Kani version changes, and keep a regression test that proves it does.
- Invalidate when the underlying compiler changes, not just when the source does.
- Handle changes to Kani's own options correctly, distinguishing flags that affect code generation
  from flags that only affect how results are reported — so that changing the latter does not force
  a rebuild, and changing the former always does.
- Avoid redundant `rustc` lowering when options change but the generated code would not.
- Depend on stable interfaces rather than internal Cargo behavior that can change underneath us.

## Current Work

Much of the original work here has landed: Kani no longer recompiles a whole project on every
invocation, and codegen-relevant options are separated from the rest. What remains is mostly about
making invalidation airtight. Active and completed work is tracked in the
[Proof Caching milestone](https://github.com/model-checking/kani/milestone/29); refer to it for
current status rather than this page.

## Resources

- [Proof Caching GitHub milestone](https://github.com/model-checking/kani/milestone/29)
- [Kani developer documentation](https://model-checking.github.io/kani/dev-documentation.html)
- [Performance comparisons](https://model-checking.github.io/kani/performance-comparisons.html) in the Kani Book

## Get Involved

This project does not currently have a lead, and we would welcome one. It suits someone interested
in build systems and toolchain plumbing: the work lives in `kani-driver` and `kani-compiler` and in
how they interact with Cargo, and it needs care about correctness rather than new verification
theory.

- If re-running Kani is slower than you would expect for the size of your edit, say so in a
  [GitHub issue](https://github.com/model-checking/kani/issues) — concrete cases of unnecessary
  rebuilding are useful. Cases where a cached result looks *stale* are more urgent still.
- Pick up or comment on work in the [Proof Caching milestone](https://github.com/model-checking/kani/milestone/29).
- Read the [Kani developer documentation](https://model-checking.github.io/kani/dev-documentation.html) before contributing.
- See [Contact]({{ "/contact/" | relative_url }}) for where to discuss, including if you would like to lead this effort.
