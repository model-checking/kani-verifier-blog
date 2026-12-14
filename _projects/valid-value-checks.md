---
title: Valid Value Checks
layout: project
summary: "Detect values that are invalid for their type with <code>-Z valid-value-checks</code>, such as a <code>bool</code> that is neither 0 nor 1."
status: Experimental
leads: 'None yet — <a href="#get-involved">looking for a lead</a>'
milestone: https://github.com/model-checking/kani/milestone/36
milestone_title: Valid value checks
---
## Overview

Every Rust type restricts which bit patterns are valid values: a `bool` is 0 or 1, a `char` is a
Unicode scalar value, an enum holds one of its discriminants, and a reference or `NonZero` is never
null. Producing a value outside those ranges is undefined behavior, even if the value is never used.
With `-Z valid-value-checks`, Kani checks the places where `unsafe` code can produce such a value:
transmutes, raw-pointer reads, union reads, `write_bytes` and similar operations.

## Example

`decode_flag` turns a byte from a wire format into a `bool`:

```rust
/// Decodes a flag byte from a wire format.
pub fn decode_flag(byte: u8) -> bool {
    // Bug: assumes the byte is 0 or 1.
    unsafe { std::mem::transmute::<u8, bool>(byte) }
}

#[kani::proof]
fn check_decode_flag() {
    let byte: u8 = kani::any();
    let _ = decode_flag(byte);
}
```

```
$ cargo kani

SUMMARY:
 ** 0 of 0 failed

VERIFICATION:- SUCCESSFUL
```

```
$ cargo kani -Z valid-value-checks

SUMMARY:
 ** 1 of 3 failed
Failed Checks: Undefined Behavior: Invalid value of type `bool`
 File: "src/lib.rs", line 11, in decode_flag

VERIFICATION:- FAILED
```

The default run succeeds because it has nothing to check: `0 of 0 failed`. A transmute between two
types of the same size cannot overflow, panic or access invalid memory. With
`-Z valid-value-checks`, Kani finds that any byte other than 0 or 1 produces an invalid `bool`.

Source: [`examples/valid-value-checks/`](https://github.com/model-checking/kani-verifier-blog/tree/main/examples/valid-value-checks).

## Motivation

The compiler relies on these invariants. Because a `bool` is only ever 0 or 1, it can store
`Option<bool>` in a single byte and use the value 2 for `None`, and it can compile a `match` on an
enum without a branch for impossible discriminants. An invalid value breaks those assumptions, and
what the program then does depends on how it was compiled.

Safe Rust cannot produce an invalid value, and `kani::any()` never produces one either. The risk is in
`unsafe` code that reinterprets bytes: parsers, serialization, FFI and low-level data structures.
That is exactly the code where a default Kani run can report success without checking anything, as
in the example. Ralf Jung's post on
[the two kinds of invariants](https://www.ralfj.de/blog/2018/08/22/two-kinds-of-invariants.html)
explains the difference between this validity invariant and the safety invariant a library can add
on top of it.

## Goals

- Check every place a value can be produced. Missing constructs are listed in
  [#3203](https://github.com/model-checking/kani/issues/3203) and include enums with multiple
  variants ([#3761](https://github.com/model-checking/kani/issues/3761)), function pointers
  ([#3760](https://github.com/model-checking/kani/issues/3760)), and references and `Box`
  ([#3759](https://github.com/model-checking/kani/issues/3759)).
- Close the soundness gaps, where an invalid value goes unreported: elements read through a slice
  pointer ([#5022](https://github.com/model-checking/kani/issues/5022)) and discriminants of enums
  that are not a scalar or scalar pair ([#5023](https://github.com/model-checking/kani/issues/5023)).
- Remove spurious failures and "unsupported" reports for valid code, such as reading through a
  `dyn Trait` pointer ([#5215](https://github.com/model-checking/kani/issues/5215)).
- Make the checks work with [quantifiers and contracts]({{ "/projects/contracts/" | relative_url }})
  ([#5193](https://github.com/model-checking/kani/issues/5193)).
- Stabilize the feature, so that it no longer needs `-Z valid-value-checks`.

## Current Work

The checks are experimental and enabled with `-Z valid-value-checks`. Active and completed work is
tracked in the [Valid value checks milestone](https://github.com/model-checking/kani/milestone/36)
and [tracking issue #2998](https://github.com/model-checking/kani/issues/2998); refer to those for
current status rather than this page.

## Resources

- [Soundness](https://model-checking.github.io/kani/soundness.html) in the Kani Book, which lists the opt-in checks
- [Undefined Behaviour](https://model-checking.github.io/kani/undefined-behaviour.html) in the Kani Book
- [Issue #2998: Tracking issue for validity invariants of unsafe operations](https://github.com/model-checking/kani/issues/2998)
- [Valid value checks GitHub milestone](https://github.com/model-checking/kani/milestone/36)

## Get Involved

This project does not currently have a lead, and we would welcome one.

- Run `-Z valid-value-checks` on `unsafe` code that reinterprets bytes and report missed invalid
  values or spurious failures as [GitHub issues](https://github.com/model-checking/kani/issues).
- Pick up or comment on work in the [Valid value checks milestone](https://github.com/model-checking/kani/milestone/36).
- Read the [Kani developer documentation](https://model-checking.github.io/kani/dev-documentation.html) before contributing.
- See [Contact]({{ "/contact/" | relative_url }}) for where to discuss, including if you would like to lead this effort.
