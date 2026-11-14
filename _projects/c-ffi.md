---
title: C FFI Support
layout: project
summary: "Verify Rust that calls into C, instead of stopping at the FFI boundary."
status: Experimental
leads: 'None yet — <a href="#get-involved">looking for a lead</a>'
milestone: https://github.com/model-checking/kani/milestone/30
milestone_title: C-FFI Support
---
## Overview

Kani verifies Rust, but a great deal of production Rust does not stop at Rust. Crates call into
libc, wrap system libraries, or link a C implementation through `build.rs`. This project is about
making verification meaningful across that boundary. The `-Z c-ffi` flag lets Kani link against C
code, so an `extern "C"` call can be translated and reasoned about rather than treated as an opaque
hole.

## Example

A C function that writes through a pointer argument, called from a Rust harness:

```c
/* clamp.c */
int clamp_in_place(int *value, int lo, int hi) {
    if (*value < lo) { *value = lo; return 1; }
    if (*value > hi) { *value = hi; return 1; }
    return 0;
}
```

```rust
unsafe extern "C" {
    fn clamp_in_place(value: *mut i32, lo: i32, hi: i32) -> i32;
}

#[kani::proof]
fn check_clamp_in_place() {
    let lo: i32 = kani::any_where(|v: &i32| *v > -1000 && *v < 1000);
    let hi: i32 = kani::any_where(|v: &i32| *v > lo && *v < 1000);
    let mut value: i32 = kani::any_where(|v: &i32| *v > -1000 && *v < 1000);

    let original = value;
    let changed = unsafe { clamp_in_place(&mut value, lo, hi) };

    assert!(value >= lo && value <= hi, "result is inside the range");
    assert_eq!(changed != 0, original != value, "report matches the edit");
}
```

```
$ cargo kani -Z c-ffi --c-lib clamp.c

Check 55: clamp_in_place.pointer_dereference.11
	 - Status: SUCCESS
	 - Description: "dereference failure: pointer outside object bounds"
	 - Location: clamp.c:4 in function clamp_in_place

SUMMARY:
 ** 0 of 56 failed

VERIFICATION:- SUCCESSFUL
```

Note the location on that check: `clamp.c:4`. Kani is not treating the call as an opaque hole and
guessing at its effects — it reasoned about the C body itself, including checking the C code's own
pointer dereferences. That is what makes the assertions about `value` after the call meaningful. An
opaque stub could not establish them, since the function communicates its result by writing through
a pointer.

Source: [`examples/c-ffi/`](https://github.com/model-checking/kani-verifier-blog/tree/main/examples/c-ffi).

## Motivation

When a verifier meets a function it cannot see, it has three options, and none of them is good. It
can refuse to proceed, which blocks verification of any crate with a C dependency. It can assume the
call does nothing, which is unsound — the real function may write through its pointer arguments. Or
it can assume the call does anything, which is sound but so imprecise that most proofs collapse into
spurious failures.

C FFI support replaces that choice with an actual translation. It matters because the FFI boundary is
exactly where Rust's guarantees stop: the compiler checks the Rust side and nothing checks the other
side, so bugs concentrate there. It is also where unsafe code is unavoidable, which makes it some of
the highest-value code to verify. A related problem is reachability — Kani's analysis currently
cannot see through FFI, so it may not even know which functions a proof depends on.

## Goals

- Translate the C ABI faithfully. Type correspondence is the bulk of the work: `void` returns versus
  Rust's unit type, `Option<&T>` decaying to `T*`, C strings, and opaque foreign types.
- Support variadic `extern` functions, which appear throughout C APIs and have no direct Rust
  equivalent.
- Build C sources the way Rust projects actually do, including C files compiled by `build.rs`.
- Reuse the verification models that CBMC already provides for common libc functions, so that
  standard calls do not each need bespoke handling.
- Fail loudly rather than silently. If a function definition is missing and gets replaced by an
  assertion, or if two C definitions clash, the user should be told — a proof that passes because a
  function was quietly stubbed out is worse than one that fails.
- Make reachability analysis see through FFI calls.

## Current Work

This is the least mature project on this site: `-Z c-ffi` exists and handles a growing subset of
cases, but most of the milestone is still open, and real-world crates with C dependencies generally
do not verify yet. Active and completed work is tracked in the
[C-FFI Support milestone](https://github.com/model-checking/kani/milestone/30) and
[issue #2068](https://github.com/model-checking/kani/issues/2068). Refer to those for current status
rather than this page.

## Resources

- [Rust feature support](https://model-checking.github.io/kani/rust-feature-support.html) in the Kani Book, which records the current state of foreign items
- [Limitations](https://model-checking.github.io/kani/limitations.html) in the Kani Book
- [Issue #2068: Enable verification of code that uses C-FFI](https://github.com/model-checking/kani/issues/2068)
- [C-FFI Support GitHub milestone](https://github.com/model-checking/kani/milestone/30)

## Get Involved

This project does not currently have a lead, and we would welcome one. It is the best fit here for
someone who knows C and the C ABI, or who has worked with CBMC: much of the work is in Kani's
code generation for foreign items and in the CBMC linker, rather than in Rust-level analysis.

- Try `-Z c-ffi` on a crate with C dependencies and report what breaks as
  [GitHub issues](https://github.com/model-checking/kani/issues). Because coverage of C constructs is
  still thin, concrete failing cases are genuinely useful here.
- Pick up or comment on work in the [C-FFI Support milestone](https://github.com/model-checking/kani/milestone/30).
- Read the [Kani developer documentation](https://model-checking.github.io/kani/dev-documentation.html) before contributing.
- See [Contact]({{ "/contact/" | relative_url }}) for where to discuss, including if you would like to lead this effort.
