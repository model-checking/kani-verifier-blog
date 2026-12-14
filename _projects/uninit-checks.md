---
title: Uninitialized Memory Checks
layout: project
summary: "Detect reads of uninitialized memory with <code>-Z uninit-checks</code>, so unsafe code that reads bytes it never wrote cannot pass verification."
status: Experimental
leads: 'None yet — <a href="#get-involved">looking for a lead</a>'
milestone: https://github.com/model-checking/kani/milestone/35
milestone_title: Uninitialized memory checks
---
## Overview

Reading uninitialized memory is undefined behavior in Rust, even for a type like `u8` where every
bit pattern is a valid value. By default, Kani treats uninitialized memory as an arbitrary value, so
code that reads it can verify. With `-Z uninit-checks`, Kani tracks which bytes have been
initialized, using shadow memory, and reports a read of any byte that has not been. It checks reads
through raw pointers directly, and uses a points-to analysis to catch references created to
uninitialized memory that are only read later.

## Example

`last_byte` writes the first `n` bytes of a buffer and then reads the fourth, whether or not it was
written:

```rust
use std::alloc::{alloc, dealloc, Layout};

/// Writes `fill` into the first `n` bytes of a new 4-byte buffer and returns
/// the buffer's last byte.
pub fn last_byte(n: usize, fill: u8) -> u8 {
    let layout = Layout::new::<[u8; 4]>();
    unsafe {
        let buf = alloc(layout);
        let mut i = 0;
        while i < n && i < 4 {
            *buf.add(i) = fill;
            i += 1;
        }
        // Bug: assumes all four bytes were written.
        let last = *buf.add(3);
        dealloc(buf, layout);
        last
    }
}

#[kani::proof]
#[kani::unwind(5)]
fn check_last_byte() {
    let n: usize = kani::any();
    kani::assume(n <= 4);
    last_byte(n, 7);
}
```

```
$ cargo kani

SUMMARY:
 ** 0 of 49 failed (1 unreachable)

VERIFICATION:- SUCCESSFUL
```

```
$ cargo kani -Z uninit-checks

SUMMARY:
 ** 2 of 85 failed (1 unreachable)
Failed Checks: Undefined Behavior: Reading from an uninitialized pointer of type `*mut u8`
 File: "src/lib.rs", line 21, in last_byte
Failed Checks: Undefined Behavior: Reading from an uninitialized pointer of type `u8`
 File: "src/lib.rs", line 21, in last_byte

VERIFICATION:- FAILED
```

The default run passes: it checks that every access stays inside the buffer, and treats the
unwritten byte as some `u8`. With `-Z uninit-checks`, Kani reports the read on line 21, which is
uninitialized whenever `n` is below 4.

Source: [`examples/uninit-checks/`](https://github.com/model-checking/kani-verifier-blog/tree/main/examples/uninit-checks).

## Motivation

Uninitialized memory appears wherever `unsafe` code manages its own buffers: `MaybeUninit`, raw
allocation, `Vec::set_len`, and memory handed across an FFI boundary. A bug in that bookkeeping is
easy to miss, because the program usually reads whatever bytes happen to be there and keeps going.
Compilers, however, may assume that such a read never happens, so the behavior can change with the
optimization level or the compiler version.

A test only finds this when it happens to take the path that skips the write, and runtime tools such
as Miri check only the paths a test executes. Kani can check every input within the harness's
bounds, but only if it treats uninitialized memory as an error rather than as an arbitrary value.
The [Kani Book](https://model-checking.github.io/kani/soundness.html) lists the check as opt-in, so a
default run says nothing about this kind of undefined behavior.

## Goals

- Support the constructs that the checks still reject or crash on. In Kani 0.68.0, code that reaches
  a function pointer or a vtable call is not supported, and that includes the formatting behind many
  panic messages: a first version of this example, which sliced its input, crashed the compiler for
  that reason. Other gaps include niche-encoded enums
  ([#5165](https://github.com/model-checking/kani/issues/5165)) and data copied by `realloc`
  ([#5239](https://github.com/model-checking/kani/issues/5239)).
- Close the soundness gaps, where uninitialized bytes go unreported: in fields at a nonzero offset
  behind `NonNull` or `Box` ([#5020](https://github.com/model-checking/kani/issues/5020)), and when a
  destructor, a stub, or a contract closure makes the write
  ([#5276](https://github.com/model-checking/kani/issues/5276)).
- Remove spurious failures, so that a report always means a real uninitialized read.
- Make the checks work with [function and loop contracts]({{ "/projects/contracts/" | relative_url }}),
  including `modifies` clauses, and with [AutoHarness]({{ "/projects/autoharness/" | relative_url }}).
- Reduce the cost of the checks on large harnesses
  ([#5199](https://github.com/model-checking/kani/issues/5199)).
- Stabilize the feature, so that it no longer needs `-Z uninit-checks`.

## Current Work

The checks are experimental and enabled with `-Z uninit-checks`. Active and completed work is tracked
in the [Uninitialized memory checks milestone](https://github.com/model-checking/kani/milestone/35)
and [tracking issue #3300](https://github.com/model-checking/kani/issues/3300); refer to those for
current status rather than this page.

## Resources

- [Soundness](https://model-checking.github.io/kani/soundness.html) in the Kani Book, which lists the opt-in checks
- [Uninitialized memory](https://model-checking.github.io/kani/rust-feature-support.html#uninitialized-memory) in the Kani Book's Rust feature support page
- [Issue #3300: Tracking issue for automatically verifying memory initialization](https://github.com/model-checking/kani/issues/3300)
- [Uninitialized memory checks GitHub milestone](https://github.com/model-checking/kani/milestone/35)

## Get Involved

This project does not currently have a lead, and we would welcome one.

- Run `-Z uninit-checks` on your own `unsafe` code and report crashes, spurious failures and missed
  reads as [GitHub issues](https://github.com/model-checking/kani/issues). A small reproducer is the
  most useful thing you can send.
- Pick up or comment on work in the [Uninitialized memory checks milestone](https://github.com/model-checking/kani/milestone/35).
- Read the [Kani developer documentation](https://model-checking.github.io/kani/dev-documentation.html) before contributing.
- See [Contact]({{ "/contact/" | relative_url }}) for where to discuss, including if you would like to lead this effort.
