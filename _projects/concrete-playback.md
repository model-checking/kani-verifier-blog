---
title: Concrete Playback
layout: project
summary: "Turn a failing check into a runnable Rust unit test with the concrete values that break it."
status: Experimental
leads: 'None yet — <a href="#get-involved">looking for a lead</a>'
milestone: https://github.com/model-checking/kani/milestone/10
milestone_title: Concrete Playback
---
## Overview

Concrete playback turns a verification failure into an ordinary Rust test. When a check comes back
as `FAILURE`, running Kani with `-Z concrete-playback --concrete-playback=[print|inplace]` generates
a `#[test]` function containing the concrete values that trigger the failure — the actual bytes that
`kani::any()` would have to return to reproduce it. `print` writes the test to stdout; `inplace`
inserts it into your source. You then run it with:

```
cargo kani playback -Z concrete-playback -- ${unit_test_func_name}
```

The result behaves like `cargo test`, so the counterexample can be debugged with `rust-gdb`, `lldb`,
print statements, or the [Kani VS Code extension](https://github.com/model-checking/kani-vscode-extension).

## Example

A harness that fails, because halving an odd `u8` and doubling it back loses the low bit:

```rust
pub fn round_trip(x: u8) -> u8 {
    x / 2 * 2
}

#[kani::proof]
fn check_round_trip() {
    let x: u8 = kani::any();
    assert_eq!(round_trip(x), x, "halving then doubling should be lossless");
}
```

```
$ cargo kani -Z concrete-playback --concrete-playback=print

Concrete playback unit test for `check_round_trip`:

#[test]
fn kani_concrete_playback_check_round_trip_3573641873093150973() {
    let concrete_vals: Vec<Vec<u8>> = vec![
        // 255
        vec![255],
    ];
    kani::concrete_playback_run(concrete_vals, check_round_trip);
}
```

That generated test is the whole point. Instead of a symbolic trace, you get `255` — a concrete odd
value — in a `#[test]` you can run under `cargo kani playback`, step through in a debugger, and keep
as a regression test after the fix. Any odd value would do; the solver happened to pick this one, so
the exact number may differ between runs.

Source: [`examples/concrete-playback/`](https://github.com/model-checking/kani-verifier-blog/tree/main/examples/concrete-playback).

## Motivation

A model checker tells you *that* a property can fail, and gives a trace through the symbolic
execution. Reading that trace is a skill of its own, and it is the single biggest obstacle for
someone new to verification: the tool has found a real bug, but the evidence is in a form they
cannot execute.

Concrete playback closes that gap by handing the counterexample back as something every Rust
developer already knows how to use. Debugging a failed proof becomes debugging a failing test, with
the normal toolchain. It also means a counterexample does not have to be thrown away once the bug is
fixed — the generated test can stay in the suite as a regression test, so verification results feed
back into everyday testing.

## Goals

- Stabilize the feature and remove the `-Z concrete-playback` gate. This milestone exists to track
  the work that stabilization still needs.
- Produce tests that are complete and informative: generated tests should contain every value needed
  to reproduce the failure, and enough context to explain what they represent.
- Work on a stable toolchain, rather than requiring nightly `rustc`.
- Fit into real projects: respect `Cargo.toml` configuration, behave correctly inside workspace
  members, and write the test to the right file.
- Extend playback to harnesses Kani generates itself, so failures found by
  [AutoHarness]({{ "/projects/autoharness/" | relative_url }}) are just as debuggable.
- Explore emitting interpreted values instead of raw byte arrays, so tests read in terms of the
  original types.

## Current Work

The feature is experimental and enabled with `-Z concrete-playback`. Active and completed work is
tracked in the [Concrete Playback milestone](https://github.com/model-checking/kani/milestone/10),
the [tracking issue (#1481)](https://github.com/model-checking/kani/issues/1481), and the
[UX tracking issue (#1536)](https://github.com/model-checking/kani/issues/1536). Refer to those for
current status rather than this page.

## Resources

- [Concrete Playback](https://model-checking.github.io/kani/reference/experimental/concrete-playback.html) in the Kani Book
- [Tracking issue #1481: Concrete playback](https://github.com/model-checking/kani/issues/1481)
- [Tracking issue #1536: UX improvements](https://github.com/model-checking/kani/issues/1536)
- [Kani VS Code extension](https://github.com/model-checking/kani-vscode-extension)
- [Concrete Playback GitHub milestone](https://github.com/model-checking/kani/milestone/10)

## Get Involved

This project does not currently have a lead, and we would welcome one. It is a good entry point into
Kani's internals: the work sits in `kani-driver` and touches code generation, counterexample
parsing, and developer experience rather than the solver.

- Use `-Z concrete-playback` on a failing proof and tell us where the generated test fell short —
  missing values, wrong file, confusing output — as [GitHub issues](https://github.com/model-checking/kani/issues).
- Pick up or comment on work in the [Concrete Playback milestone](https://github.com/model-checking/kani/milestone/10).
- Read the [Kani developer documentation](https://model-checking.github.io/kani/dev-documentation.html) before contributing.
- See [Contact]({{ "/contact/" | relative_url }}) for where to discuss, including if you would like to lead this effort.
