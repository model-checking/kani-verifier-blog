---
title: Stubbing
layout: project
summary: "Replace a function with a model during verification, so code that depends on the environment or on unsupported features can still be verified."
status: Experimental
leads: 'None yet — <a href="#get-involved">looking for a lead</a>'
milestone: https://github.com/model-checking/kani/milestone/20
milestone_title: Stubbing
---
## Overview

Stubbing lets a harness swap a function or method for another one during verification. The
`#[kani::stub(original, replacement)]` attribute names the pair, and `-Z stubbing` enables the
feature. Kani checks that the replacement's signature is compatible with the original, prints every
stub it applies, and lets harnesses share groups of stubs through stub sets.

## Example

`shard` uses the process id, which comes from a system call that Kani cannot model:

```rust
fn current_pid() -> u32 {
    std::process::id()
}

/// Picks which of `num_shards` shards this process writes to.
pub fn shard(num_shards: u32) -> u32 {
    current_pid() % num_shards
}

#[cfg(kani)]
fn any_pid() -> u32 {
    kani::any()
}

#[kani::proof]
fn check_shard_without_stub() {
    let n: u32 = kani::any();
    kani::assume(n > 0);
    assert!(shard(n) < n);
}

#[kani::proof]
#[kani::stub(current_pid, any_pid)]
fn check_shard() {
    let n: u32 = kani::any();
    kani::assume(n > 0);
    assert!(shard(n) < n);
}
```

```
$ cargo kani -Z stubbing

Checking harness check_shard...
  - Stub: current_pid -> any_pid

SUMMARY:
 ** 0 of 4 failed

VERIFICATION:- SUCCESSFUL

Checking harness check_shard_without_stub...

SUMMARY:
 ** 1 of 5 failed (4 undetermined)
Failed Checks: call to foreign "C" function `getpid` is not currently supported by Kani. Please post your example at https://github.com/model-checking/kani/issues/2423
 File: ".../libc-0.2.189/src/unix/mod.rs", line 1122, in std::sys::process::unix::common::getpid

VERIFICATION:- FAILED

Complete - 1 successfully verified harnesses, 1 failures, 2 total.
```

Without the stub, the harness reaches `getpid` and Kani reports a failure instead of a proof. With
the stub, `current_pid` returns an arbitrary `u32`, so the proof covers every process id the
operating system could hand back, not just the one a test happens to run with. The stub is also an
assumption: the result holds for `any_pid`, and it is only as strong as the claim that `any_pid`
can return everything `current_pid` can.

Source: [`examples/stubbing/`](https://github.com/model-checking/kani-verifier-blog/tree/main/examples/stubbing).

## Motivation

Real code talks to its environment: clocks, process ids, random numbers, files and sockets. Much of
it also reaches code Kani cannot verify, such as foreign functions, or code that is too expensive to
unfold inside a proof. Without a way to replace those calls, a harness either fails on an unsupported
construct, as in the example, or never finishes.

A stub turns that dependency into a model the proof can reason about. Often the model is
nondeterministic, which makes the proof stronger than a test: it covers every value the environment
could produce. A stub can also be a simpler implementation of the same behavior, or, with
[function contracts]({{ "/projects/contracts/" | relative_url }}), the verified contract of the
function it replaces (`#[kani::stub_verified]`).

Because every stub is an assumption, stubbing has to be predictable. A stub that is silently not
applied, or applied to the wrong function, changes what a proof means without changing its output.
[#5094](https://github.com/model-checking/kani/issues/5094), now fixed, was such a case: stubs were
not applied to calls that the compiler had inlined at higher optimization levels, which produced
false proofs.

## Goals

- Stabilize stubbing so that it no longer needs `-Z stubbing`. The tracking issue is
  [#1809](https://github.com/model-checking/kani/issues/1809).
- Make sure a stub applies to every call of the function it replaces, at every optimization level.
- Support the remaining kinds of items, such as default trait methods that a type does not override
  ([#4588](https://github.com/model-checking/kani/issues/4588)).
- Add uninterpreted function stubs, which stand for any function with a given signature
  ([#3112](https://github.com/model-checking/kani/issues/3112)).
- Stub unreachable functions automatically to reduce compilation and verification cost
  ([#2084](https://github.com/model-checking/kani/issues/2084)).
- Improve validation of stubs whose lifetimes differ from the original's
  ([#2007](https://github.com/model-checking/kani/issues/2007)).

## Current Work

Stubbing is experimental and enabled with `-Z stubbing`. Recent work fixed name resolution for
foreign functions, added stub sets, and moved the feature toward stabilization. Active and completed
work is tracked in the [Stubbing milestone](https://github.com/model-checking/kani/milestone/20) and
[issue #1809](https://github.com/model-checking/kani/issues/1809); refer to those for current status
rather than this page.

## Resources

- [Stubbing](https://model-checking.github.io/kani/reference/experimental/stubbing.html) in the Kani Book
- [RFC 0002: Function Stubbing](https://model-checking.github.io/kani/rfc/rfcs/0002-function-stubbing.html)
- [Issue #1809: Tracking issue for function and method stubbing](https://github.com/model-checking/kani/issues/1809)
- [Stubbing GitHub milestone](https://github.com/model-checking/kani/milestone/20)

## Get Involved

This project does not currently have a lead, and we would welcome one.

- Try stubbing on code that talks to its environment and report stubs that Kani rejects, or applies
  in ways you did not expect, as [GitHub issues](https://github.com/model-checking/kani/issues).
- Pick up or comment on work in the [Stubbing milestone](https://github.com/model-checking/kani/milestone/20).
- Read the [Kani developer documentation](https://model-checking.github.io/kani/dev-documentation.html) before contributing.
- See [Contact]({{ "/contact/" | relative_url }}) for where to discuss, including if you would like to lead this effort.
