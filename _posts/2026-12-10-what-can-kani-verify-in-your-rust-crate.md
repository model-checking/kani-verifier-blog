---
title: "What Can Kani Verify in Your Rust Crate?"
layout: post
---
Authors: [Aryan Arun](https://github.com/acearyanarun), [Srivatsan Samraj](https://github.com/srivatsansamraj), [Yanjun Chen](https://github.com/CYJ904), [Tianshu Huang](https://github.com/Tianshu-Huang), [Jieyou Zhao](https://github.com/wodex1nhaoIeng)

<a id="first-char-example"></a>

Consider this small Rust function:

```rust
pub fn first_char(s: &str) -> &str {
    if s.is_empty() { "" } else { &s[..1] }
}
```

`first_char("hello")` returns `"h"`, and `first_char("")` returns `""`. Both look fine. But `first_char("é")` panics: `é` takes two bytes in UTF-8, and `&s[..1]` cuts it in half.

A unit test could catch this, but only if someone thought to include a string that starts with a multibyte character. Kani, a verifier for Rust, can check every string up to a chosen length and find the same bug. With AutoHarness, it does so without anyone writing a test or a proof: `cargo kani autoharness -Z autoharness` generates a proof harness[^proof-harness] for each function it can, and verifies it.

We tried this on the Rust standard library and its dependencies, which together contained 41,741 functions as of November 2026. AutoHarness generated 26,726 harnesses, and Kani reported success for 15,535 of them. Those numbers take some reading. Some successes had nothing to check. Many failures are expected rather than bugs: AutoHarness does not read documentation, so an `unsafe` function without a [contract](#autoharness-preconditions) is checked with every argument its type allows, including the invalid pointers its documentation rules out. Another 14,489 functions were skipped, each with a reason.

This post explains how to read those results. We start with what Kani checks and how AutoHarness writes a harness, then look at the standard library results, explain what each kind of result means, and finish with a small crate you can try yourself.

## Proofs without writing proofs

[Kani](https://model-checking.github.io/kani/) is a model checker for Rust. To understand how it works, think of how a unit test runs a function on inputs you choose. In contrast, Kani analyzes a function using all possible inputs (based on the input types) and reports whether its checks hold or whether it found an input that breaks one. By default, Kani checks for panics (including failed `assert!`s and `unwrap()` on `None`), arithmetic overflow, out-of-bounds accesses, and invalid memory accesses such as dereferencing a null or dangling pointer. Checks for some other kinds of undefined behavior, such as producing invalid values or reading uninitialized memory, are opt-in.[^supported-checks] A success means that none of the enabled checks can fail.

To verify a function, Kani normally needs a *proof harness*, a small function annotated with `#[kani::proof]` that creates arbitrary inputs and calls the code under verification:

```rust
// Estimate the space needed for four-byte items.
pub fn estimate_size(count: u32) -> u32 {
    count * 4
}

#[kani::proof]
fn check_estimate_size() {
    let x: u32 = kani::any(); // stands for every possible u32
    estimate_size(x);
}
```

Here, `kani::any()` represents every possible `u32` value, from zero to `u32::MAX`. Kani therefore considers inputs large enough to make `count * 4` overflow. The [nondeterministic variables tutorial](https://model-checking.github.io/kani/tutorial-nondeterministic-variables.html#nondeterministic-variables) explains this further.

Many harnesses follow this pattern: create an arbitrary value for each argument, then call the function. AutoHarness writes them for you. Take a crate that contains only `estimate_size`, with no harness, and run:

```text
$ cargo kani autoharness -Z autoharness

Failed Checks: attempt to multiply with overflow
 File: "src/lib.rs", line 3, in estimate_size

VERIFICATION:- FAILED

No proof harnesses (functions with #[kani::proof]) were found to verify.

Autoharness Summary:
| Crate    | Selected Function | Kind of Automatic Harness | Verification Result |
| my_crate | estimate_size     | #[kani::proof]            | Failure             |

Complete - 0 successfully verified functions, 1 failures, 1 total.
```

Kani found no handwritten harness, so AutoHarness selected `estimate_size` and generated one equivalent to `check_estimate_size` above: one `kani::any()` value for `count`, then a call to `estimate_size`. Kani ran that harness and found that `count * 4` overflows for large values of `count`. The generated harness exists only inside Kani; your source code is not changed. Harness generation is deterministic and does not use an LLM.

<a id="autoharness-preconditions"></a>

An input can have the right Rust type and still violate a function's requirements. For example, a `*const u32` argument can be null, while a function that dereferences it may require it to point to a valid `u32`. AutoHarness cannot infer that requirement from documentation. A [function contract](https://model-checking.github.io/kani/reference/experimental/contracts.html) can state it as a precondition. When a function has one, AutoHarness generates a harness for the contract: it still generates arbitrary pointers, but assumes the precondition before calling the function, so only valid pointers reach it. With `-Z function-contracts`, Kani also checks the precondition when verifying callers.

When AutoHarness cannot generate a suitable harness for a function, for example because it does not know how to construct one of the arguments, it skips the function and reports the reason. A skipped function is not verified. Some skips only need an option. For the [`first_char` function from the introduction](#first-char-example), AutoHarness needs `--bounded-arguments` to generate strings up to a length bound. The [skip table](#skipped-not-tried) shows other reasons and how to address them.

AutoHarness is still experimental, so it requires `-Z autoharness`. The [AutoHarness chapter of the Kani Book](https://model-checking.github.io/kani/reference/experimental/autoharness.html) covers the available options.

The two-minute video below recaps these steps for `first_char`: AutoHarness generates the harness, Kani's model checker finds the input `"é"` that breaks it, and the video ends with the standard library results we look at next.

<figure style="margin: 0 0 15px;">
  <video controls preload="metadata" playsinline style="width: 100%; height: auto;"
         poster="{{ '/assets/videos/autoharness-overview-poster.jpg' | relative_url }}">
    <source src="{{ '/assets/videos/autoharness-overview.mp4' | relative_url }}" type="video/mp4">
    Your browser cannot play this video. <a href="{{ '/assets/videos/autoharness-overview.mp4' | relative_url }}">Download it</a> instead.
  </video>
</figure>

## Case study: the Rust standard library

The [Verify Rust Std Lib](https://github.com/model-checking/verify-rust-std) project is a community effort to verify the Rust standard library. We applied AutoHarness to `core`, `alloc`, `std`, and dependencies such as `compiler_builtins`, `hashbrown` and `libc` using the project's `scripts/run-kani.sh --run autoharness` workflow. It invokes `kani autoharness -Z autoharness --std ./library`, along with the unstable features needed for the library's contracts.

The standard library is a difficult target for automatic harness generation. It is large, makes extensive use of generics, and contains a significant amount of `unsafe` code. Its size creates thousands of verification tasks. For generic functions, AutoHarness must find concrete types that satisfy the trait bounds, and it skips functions when it cannot find suitable types. Many `unsafe` functions also have safety preconditions that AutoHarness cannot infer from documentation.

### What the numbers say

The numbers below come from the run of 2026-11-16, with Kani built from `main` at commit [`0aac16ef6`](https://github.com/model-checking/kani/commit/0aac16ef6) and the verify-rust-std library at commit [`25b2b24`](https://github.com/model-checking/verify-rust-std/commit/25b2b24c82a960734a2bab082784747b9b785177), which is synced to `nightly-2026-10-23`, on `x86_64-unknown-linux-gnu`.

We parsed the verification log to assign each generated harness one of four verdicts.

- **Verified** means Kani reported success.
- **Failed** means a check failed or the harness reached code Kani could not model.
- **Timed out** means Kani exceeded the time limit.
- **Error** means Kani stopped before reaching a verdict, for example because it ran out of memory.

Of the 41,741 functions, 526 are Kani's own internal functions or existing proof harnesses, which AutoHarness leaves out of its results. That leaves 41,215 candidate functions: AutoHarness generated 26,726 harnesses and skipped 14,489 functions. Every generated harness had a recorded outcome.

| Outcome   | Harnesses | Share |
|-----------|----------:|------:|
| Verified  | 15,535    | 58.1% |
| Failed    | 10,114    | 37.8% |
| Timed out | 974       | 3.6%  |
| Error     | 103       | 0.4%  |

<a id="zero-checks"></a>

The verified row needs one caveat: 5,389 of those harnesses (20.2% of all harnesses) had no checks to run. This happens when the code a harness reaches contains no operation that any of the checks described [above](#proofs-without-writing-proofs) applies to. A function that only compares two integers, for example, cannot panic, overflow, or access invalid memory. With nothing that can fail, Kani reports success, and the harness's [verification summary](https://model-checking.github.io/kani/verification-results.html#verification-summary) shows `0 of 0 failed`. Such a success is accurate, but it says little. In particular, it does not rule out undefined behavior that only the opt-in checks detect. The other 10,146 harnesses (38.0%) verified at least one check.

Most of the harnesses that finished did so quickly: the median verification time was 0.06 seconds, and 90% finished in under 0.6 seconds. For most functions, verification time was not the obstacle. The harder questions are which inputs a harness covered and why a check failed.

The results also vary by function type. The project's analysis tool classifies functions as *safe*, *unsafe*, or *safe abstractions*. A safe abstraction is a safe function that uses `unsafe` code internally:

| Function kind    | Harnesses | Verified | Failed | Timed out | Error |
|------------------|----------:|---------:|-------:|----------:|------:|
| Safe             | 14,982    | 67.8%    | 28.7%  | 3.3%      | 0.2%  |
| Safe abstraction | 1,328     | 71.2%    | 20.6%  | 4.7%      | 3.4%  |
| Unsafe           | 5,573     | 16.5%    | 81.8%  | 1.6%      | 0.1%  |

Our analysis script could not classify the remaining 4,843 harnesses, most likely because AutoHarness names a harness after the instantiation it verifies, such as `panicking::begin_panic::<i32>`, while the script looks up the generic definition. They still have verdicts and are counted in the outcome table above.[^unclassified]

In this run, more than two thirds of the harnesses for safe functions and safe abstractions verified. More than four out of five harnesses for unsafe functions failed. Neither number means the standard library is broken. About half of all failures, 5,078 of 10,114, are harnesses that reached an operation Kani cannot model yet, mostly in `core::arch` (see [case 4](#unsupported-operations) below). And for `unsafe` functions, a failure is the expected result when the function has no contract. Consider these three functions:

| Function           | Verdict  | Failed checks |
|--------------------|----------|--------------:|
| `ptr::read::<i32>`  | Failed   | 2             |
| `ptr::write::<i32>` | Failed   | 2             |
| `ptr::read_volatile` | Verified | 0             |

AutoHarness prepares arguments automatically, much as a handwritten harness uses `kani::any()`. The generated pointer inputs include null, out-of-bounds, and valid pointers. The type `*const T` allows these pointer values, but `ptr::read` requires its caller to supply a pointer valid for reading a `T`. That extra requirement is written in its documentation. AutoHarness does not read the documentation to constrain the generated inputs, so Kani also checks the function with invalid pointers and reports undefined behavior when they are dereferenced.

A function contract makes that extra requirement available to Kani as a precondition. For `ptr::read_volatile`, the Verify Rust Std Lib project has added `#[safety::requires(ub_checks::can_dereference(src))]`. AutoHarness still generates pointer inputs, but its contract harness assumes this condition before checking the function, excluding null and out-of-bounds pointers from that proof. With `-Z function-contracts`, Kani normally also checks the condition at call sites, so a caller that can pass an invalid pointer fails verification.[^no-assert-contracts] The [`read_first` example](#documented-preconditions) shows how to express this requirement for your own function.

The run also included:

- **Generic code.** For a generic function, AutoHarness picks a concrete type and verifies that version, such as `ptr::read::<i32>`. The summary table prints that name, and the result holds for that instantiation only. We explain how the type is chosen [later in the post](#which-instantiation).
- **Formatting.** In our run, 1,275 harnesses checked formatting implementations such as `Debug` and `Display`, and 996 of them verified. Formatting code runs in log lines, error messages and panic messages, and it can panic or overflow like any other code. The [`Ratio` example](#real-bug-example) below divides by zero inside `Display`. A handwritten harness exists only if someone decides a function needs one. AutoHarness does not depend on that choice: it attempts a harness for each candidate function in the crate, so these implementations were checked wherever it could generate one.
- **Small, total functions.** Functions such as `char::len_utf8` and `time::Duration::from_secs` verify outright. Their result holds for every input.

There are still functions that AutoHarness cannot handle automatically. Some take an argument type it cannot generate. For example, it does not construct structs with lifetime parameters, such as `struct Parser<'a> { input: &'a [u8] }`, so it skips functions that take one and reports a missing `Arbitrary` implementation. Others take inputs that need a bound: AutoHarness skips the [`first_char` function from the introduction](#first-char-example) by default because its `&str` argument requires a string-length bound, enabled with `--bounded-arguments`. Other harnesses are too expensive to verify within the time limit. The next section looks at these cases using smaller examples.

## How to read the results

An AutoHarness run answers two different questions for each function:

1. Can AutoHarness prepare this function for verification?
2. If the function is ready for verification, can Kani prove the standard supported properties for this function?

A skipped function never reaches verification. A generated harness does, but that does not mean it passes. It may verify, fail, time out, or end in an error. Keeping those stages separate makes the results much easier to interpret.


### Success: what is proved, and for which inputs

A success means the function passed the checks for every input covered by the harness. Three terms help pin down what that tells you:

- **Soundness.** A verifier is *sound* if a success really means that no covered input can make a checked property fail. Kani aims to be sound, under assumptions and with known caveats that the Kani Book lists on its [Soundness](https://model-checking.github.io/kani/soundness.html) page.
- **Correctness.** A sound success does not mean the function is *correct*. The default checks catch failures such as panics and overflow, but they do not know what the function is supposed to return. [What is checked](#what-is-checked) below shows the difference.
- **Vacuity.** A success is *vacuous* if no input reaches the code under verification, so nothing was actually checked. AutoHarness detects this case and reports it as a failure, as the [`Percent` example](#percent-example) shows. A related, weaker case is a success with nothing to check, which Kani shows as `0 of 0 failed`, as in [the standard library results](#zero-checks).

With those terms in mind, look at three things: what is checked, which instantiation of a generic function was verified, and which inputs the harness covered.

<a id="what-is-checked"></a>

**What is checked.** By default, AutoHarness checks for problems such as panics, arithmetic overflow, and invalid memory accesses. A success under these checks is a real guarantee, but it answers a specific question: can this function fail at run time? Stronger questions need more from you:

| To show that a function...                                 | Use |
|------------------------------------------------------------|-----|
| does not panic, overflow, or access invalid memory         | a default AutoHarness run |
| does not create invalid values or read uninitialized memory | add `-Z valid-value-checks` and `-Z uninit-checks` |
| returns the expected result                                | assertions in a proof harness, or a [function contract](https://model-checking.github.io/kani/reference/experimental/contracts.html) |
| behaves correctly for any number of loop iterations        | [loop contracts](https://model-checking.github.io/kani/reference/experimental/loop-contracts.html) |

A function can pass the first two rows and still return the wrong answer. Consider this function, which is meant to tell whether a number is even:

```rust
pub fn is_even(n: u32) -> bool {
    n % 2 == 1
}
```

The comparison is reversed: `is_even(2)` returns `false`. AutoHarness still reports success because the function does not panic, overflow, or access invalid memory. To catch the wrong answer, add `assert!(is_even(2))` to a proof harness, or write a [function contract](https://model-checking.github.io/kani/reference/experimental/contracts.html) that specifies the expected result.

Loop contracts state conditions that must hold before a loop starts and after each iteration. Kani checks these conditions and uses them to reason about the loop without expanding every iteration, so the proof can cover any number of iterations, and therefore any input size, as long as the harness does not separately limit input sizes.

<a id="which-instantiation"></a>

**Which instantiation.** Kani verifies concrete code, so for a generic function AutoHarness picks one set of types and generates one harness for it. It first tries common types in this order, using the same type for every type parameter: `i32`, `u32`, `usize`, `u8`, `i64`, `u64`, `f64`, `f32`, `bool`, `char`. It takes the first one that satisfies the trait bounds. If none does, it tries a limited number of other combinations, including types that implement the required traits, and finally `()`. A `usize` const generic parameter, such as an array length, is set to `2`. If nothing fits, or a const generic parameter has another type such as `bool`, AutoHarness skips the function. These are the generic rows in the [skip table](#skipped-not-tried). Consider:

```rust
fn foo<T: Eq, const N: usize>(x: [T; N], y: [T; N]) {
    if x == y {
        panic!("x and y are equal");
    }
}
```

AutoHarness verifies `foo::<i32, 2>`, choosing `i32` for `T` and `2` for `N`. Both inputs are therefore two-element `i32` arrays. Kani finds inputs where the arrays are equal and reports a failure. The summary table shows the chosen type and array length explicitly. Had it succeeded, the result would not cover `foo::<u64, 3>` or any other instantiation.

```text
| Crate    | Selected Function | Kind of Automatic Harness | Verification Result |
| my_crate | foo::<i32, 2>     | #[kani::proof]            | Failure             |
```

**Which inputs.** Every proof rests on assumptions, and for an automatic harness the most important ones concern its inputs: a success covers only the inputs AutoHarness generates. For integer, `bool`, and `char` arguments, AutoHarness covers every value allowed by the type, that is, every value that satisfies the type's [safety invariant](https://www.ralfj.de/blog/2018/08/22/two-kinds-of-invariants.html): both `true` and `false` for a `bool`, or all integers from 0 to 255 for a `u8`. Any preconditions on the function further restrict which inputs are checked.

For some types, AutoHarness needs a size limit. For example, it generates `&str` arguments only when you enable `--bounded-arguments`, which limits their length. By default, it skips the [`first_char` function from the introduction](#first-char-example) and reports the reason:

```text
| Crate    | Skipped Function | Reason for Skipping                                  |
| my_crate | first_char       | Requires --bounded-arguments for argument(s) s: &str |
```

With `--bounded-arguments`, the harness covers every valid UTF-8 string of up to 4 bytes, and it fails inside the string slicing code of `core`:

```text
Failed Checks: This is a placeholder message; Kani doesn't support message formatted at runtime
 File: ".../library/core/src/str/traits.rs", line 459, in core::str::traits::<impl std::slice::SliceIndex<str> for std::ops::RangeTo<usize>>::index

| Crate    | Selected Function | Kind of Automatic Harness | Verification Result |
| my_crate | first_char        | #[kani::proof] (bounded)  | Failure             |
```

The check fails because `&s[..1]` panics when byte 1 is not a character boundary, as with a string starting with `"é"`. Tests using only ASCII strings would miss this case. Kani prints the placeholder text because it does not yet support panic messages formatted at run time. Slicing at the end of the first character fixes the bug:

```rust
pub fn first_char(s: &str) -> &str {
    match s.char_indices().nth(1) {
        Some((end, _)) => &s[..end],
        None => s,
    }
}
```

```text
| Crate    | Selected Function | Kind of Automatic Harness | Verification Result |
| my_crate | first_char        | #[kani::proof] (bounded)  | Success             |
```

The `(bounded)` marker matters: this success proves that the checks pass for every valid UTF-8 string up to 4 bytes long. It says nothing about longer strings. Kani prints the bounds used in each run. You can increase them with `--string-bound`, `--slice-bound` and `--bounded-arbitrary-bound`, though verification may take longer.

Input size limits determine which inputs are generated. The [loop-unwinding limit](https://model-checking.github.io/kani/tutorial-loop-unwinding.html) controls how many loop iterations Kani expands while analyzing those inputs. If a loop can exceed that limit, Kani reports a failed unwinding check; it does not establish a successful proof for those inputs.

The string example shows why it matters to know which inputs AutoHarness generates. For a `Vec`, length is only part of the picture: it also has a capacity, the number of elements it can hold without reallocating. AutoHarness sets that capacity to the vector's length, or 1 when empty. A successful run therefore does not cover other capacity values.

For shared values such as `Rc` and `Arc`, the number of references matters too. AutoHarness starts each generated value with one strong reference and no weak references. It does not cover situations where other owners or weak references already exist.

For pointers, we also need to consider the memory they refer to. Generated raw pointers are always aligned, and when they point to a valid object, its memory is initialized. Separate reference or pointer arguments never refer to the same memory. Bugs that require misalignment, uninitialized pointees, or sharing between arguments are therefore not covered by these inputs.

Together, these are the assumptions behind every AutoHarness success, and they apply even without a `(bounded)` marker. A success covers the generated inputs; it does not rule out bugs that require one of these omitted cases. The [soundness caveats](https://model-checking.github.io/kani/reference/experimental/autoharness.html#soundness-caveats) section of the Kani Book explains the restrictions in more detail.

### Failure: a question, not a verdict

A failure may point to a bug, a missing precondition, an input the program would never create, or an unsupported operation. The four cases below illustrate these possibilities.

<a id="real-bug-example"></a>

**1. A real bug.** Let's take a look at this `Display` implementation that divides by a field that can be zero:

```rust
use std::fmt;
pub struct Ratio {
    pub num: u32,
    pub den: u32,
}

impl fmt::Display for Ratio {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.num / self.den)
    }
}
```

We did not write a harness for `Ratio`, and the type has no methods of its own. AutoHarness still found its `Display` implementation and reported `attempt to divide by zero`:

```text
Failed Checks: attempt to divide by zero
 File: "src/lib.rs", line 10, in <Ratio as std::fmt::Display>::fmt

| Crate    | Selected Function                 | Kind of Automatic Harness | Verification Result |
| my_crate | <Ratio as std::fmt::Display>::fmt | #[kani::proof]            | Failure             |
```

<a id="documented-preconditions"></a>

**2. A rule that only the documentation states.** This is what happened with `ptr::read` in the standard library. The function requires a valid pointer, but that requirement has to be expressed as a precondition for Kani to use it. For a similar function, the precondition takes one line:

```rust
#[cfg_attr(kani, kani::requires(kani::mem::can_dereference(ptr)))]
pub unsafe fn read_first(ptr: *const u32) -> u32 {
    unsafe { *ptr }
}
```

Without the `requires` line, Kani reports a null dereference and an out-of-bounds dereference:

```text
Failed Checks: null pointer dereference occurred
 File: "src/lib.rs", line 2, in read_first
Failed Checks: dereference failure: pointer outside object bounds
 File: "src/lib.rs", line 2, in read_first
```

With the precondition, Kani verifies `read_first` for valid pointers, and verification succeeds. But callers must satisfy the same requirement. For example, this caller passes a null pointer:

```rust
#[kani::proof]
fn caller_passes_null() {
    unsafe { read_first(std::ptr::null()); }
}
```

With `-Z function-contracts`, Kani reports a failed precondition check. The relevant output is:

```text
Failed Checks: kani::mem::can_dereference(ptr)
VERIFICATION:- FAILED
```

The pointer requirement is now an explicit part of verifying callers, instead of a rule they must find in the documentation.

A precondition can also restrict verification to inputs that avoid a documented panic. For example, `char::to_digit` documents a panic for a radix outside `2..=36`. A precondition `(2..=36).contains(&radix)` restricts verification to that range, but also makes Kani report a precondition failure for any caller that can pass a radix outside it. This applies to ordinary harnesses with `-Z function-contracts`, even without `stub_verified`. It does not verify the documented panic behavior.

Contracts require `-Z function-contracts`, and memory predicates such as `kani::mem::can_dereference` also require `-Z mem-predicates`. See the [`kani::mem` documentation](https://model-checking.github.io/kani/crates/doc/kani/mem/index.html).

**3. An input that can never happen.** If a type has no `Arbitrary` implementation, AutoHarness may construct it by assigning values to its fields independently. That can produce values the program would never normally create. Consider a month type where the number should always be between 1 and 12:

```rust
pub struct Month {
    number: u8, // always in 1..=12
}

impl Month {
    pub fn new(number: u8) -> Option<Month> {
        if (1..=12).contains(&number) { Some(Month { number }) } else { None }
    }

    pub fn days(&self) -> u8 {
        const DAYS: [u8; 12] = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
        DAYS[(self.number - 1) as usize]
    }
}
```

AutoHarness tries `Month { number: 0 }`, and `Month::days` fails with an overflow and an out-of-bounds index. But `Month::new` rejects that value, and code outside the module cannot construct it directly. To express this restriction, we can:

- write the rule as a [`kani::Invariant`](https://model-checking.github.io/kani/crates/doc/kani/trait.Invariant.html), a three-line `is_safe` method that returns `(1..=12).contains(&self.number)`;
- or write nothing, and run with `--constructor-args`, which makes AutoHarness create every `Month` through `Month::new`.

Both approaches allow `Month::days` to verify. With `--constructor-args`, the result is marked `(ctor)` because the proof covers values produced by `Month::new`. It is a narrower claim than verifying every possible field value.

Without either fix:

```text
Failed Checks: attempt to subtract with overflow
 File: "src/lib.rs", line 12, in Month::days
Failed Checks: index out of bounds: the length is less than or equal to the given index
 File: "src/lib.rs", line 12, in Month::days
```

With the invariant:

```rust
#[cfg(kani)]
impl kani::Invariant for Month {
    fn is_safe(&self) -> bool {
        (1..=12).contains(&self.number)
    }
}
```

```text
| Crate    | Selected Function | Kind of Automatic Harness | Verification Result |
| my_crate | Month::days       | #[kani::proof]            | Success             |
| my_crate | Month::new        | #[kani::proof]            | Success             |
```

With `cargo kani autoharness -Z autoharness --constructor-args`:

```text
| Crate    | Selected Function | Kind of Automatic Harness | Verification Result |
| my_crate | Month::days       | #[kani::proof] (ctor)     | Success             |
| my_crate | Month::new        | #[kani::proof]            | Success             |
```

`--constructor-args` also assumes conditions that a type asserts about its fields in at least two of its methods. Because both mechanisms may rule out values that are in fact valid, they are opt-in, and the results they affect are marked `(ctor)`, with one current exception: values of a type with its own `Arbitrary` implementation can be filtered without the marker.

<a id="percent-example"></a>

**What if a filter rejects every input?** A filter that rejects everything can make a function unreachable during verification. The result would be a *vacuous* proof: it succeeds only because nothing is checked. AutoHarness checks for this case. Here, a typo in the constructor rejects every value:

```rust
pub struct Percent {
    value: u8, // meant to be in 0..=100
}

impl Percent {
    pub fn new(value: u8) -> Option<Percent> {
        if value <= 100 && value > 100 { Some(Percent { value }) } else { None }
    }

    pub fn complement(&self) -> u8 {
        100 - self.value
    }
}
```

With `--constructor-args`, no `Percent` value can be created. AutoHarness reports `Percent::complement` as a failure rather than treating the unreachable call as a successful proof:

```text
Vacuous harness: no generated input reaches `my_crate::Percent::complement`

| Crate    | Selected Function   | Kind of Automatic Harness | Verification Result |
| my_crate | Percent::new        | #[kani::proof]            | Success             |
| my_crate | Percent::complement | #[kani::proof] (ctor)     | Failure             |
```

`Percent::new` still verifies because it has no check that can fail. The vacuity check on `Percent::complement` is what reveals the problem.

<a id="unsupported-operations"></a>

**4. Kani does not support this code yet.** Kani also reports a failure when a harness reaches an operation it cannot model. This accounted for 5,078 of the 10,114 failed harnesses in the standard library run, mostly in `core::arch`.

### Timeout or error: no answer yet

A timeout means Kani did not finish within the time limit, which defaults to 60 seconds per automatic harness. Increase it with `--harness-timeout` if needed.

An error means verification stopped before a verdict, for example because Kani or CBMC ran out of memory.

### Skipped: not tried

A skipped function did not reach verification because AutoHarness could not generate a suitable harness for it. About 14,500 standard library functions were skipped. The table below shows the reasons reported for those functions:

| Reason for skipping            | Functions | Share | What you can do |
|--------------------------------|----------:|------:|-----------------|
| Missing `Arbitrary`            | 6,806     | 47.0% | implement `kani::Arbitrary` for the argument type, or for the field that blocks automatic derivation |
| Generic: no candidate type     | 3,696     | 25.5% | write a harness for the types you use |
| Non-`usize` const generic      | 1,581     | 10.9% | write a harness by hand |
| Requires bounded arguments     | 1,379     | 9.5%  | rerun with `--bounded-arguments` |
| Generic: search limit reached  | 680       | 4.7%  | write a harness for the types you use |
| No function body               | 178       | 1.2%  | nothing to verify, as for compiler intrinsics |
| Const block on a const generic | 122       | 0.8%  | write a harness by hand |
| Compile-time only              | 49        | 0.3%  | nothing to verify at run time |

These counts come from the 2026-10-27 listing run (Kani `cd355b0bc`, verify-rust-std [#737](https://github.com/model-checking/verify-rust-std/pull/737), without `--bounded-arguments`). That run reported 14,491 skipped functions, compared with 14,489 in the 2026-11-16 run.

AutoHarness reports the first skip reason it encounters, so a function may have additional limitations. We used this breakdown to identify recurring problems and organize them into [GitHub issues](https://github.com/model-checking/kani/issues/4879). Several have already been fixed.

These functions were not verified, but the skip reasons show where AutoHarness still needs work.

## Try it on your own crate

To see how this works on a smaller project, we wrote a color-parsing crate with four functions for this post. The examples include a successful proof, a string-handling bug, an overflow that needs a precondition, and a formatting implementation.

The latest Kani release, 0.68.0, does not yet include all the AutoHarness features described in this post, so build Kani from source. The commands below check out the commit we used, so your output should match ours. Once a newer release is available, `cargo install --locked kani-verifier && cargo kani setup` is enough.

```sh
git clone https://github.com/model-checking/kani.git
cd kani
git checkout cfa7932373
git submodule update --init
```

Install the [build dependencies for your platform](https://model-checking.github.io/kani/build-from-source.html#dependencies), then build Kani and create the example crate in the same shell.

```sh
cargo build-dev
export PATH="$PWD/scripts:$PATH"
cd ..
cargo new --lib tinycolor
cd tinycolor
```

`cargo new` creates a placeholder `src/lib.rs`. Replace it with the crate's code:

```rust
use std::fmt;

/// An sRGB color.
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb {
    /// Parses the short CSS form `#rgb`, so that `#f0a` becomes `#ff00aa`.
    pub fn from_short_hex(s: &str) -> Option<Rgb> {
        let digits = s.strip_prefix('#')?;
        if digits.len() != 3 {
            return None;
        }
        let channel = |i: usize| u8::from_str_radix(&digits[i..i + 1], 16).ok().map(|v| v * 17);
        Some(Rgb { r: channel(0)?, g: channel(1)?, b: channel(2)? })
    }

    /// Mixes `self` with `other`, where `weight` is the percentage of `self`.
    pub fn mix(&self, other: &Rgb, weight: u8) -> Rgb {
        let w = weight as u16;
        let channel = |a: u8, b: u8| ((a as u16 * w + b as u16 * (100 - w)) / 100) as u8;
        Rgb { r: channel(self.r, other.r), g: channel(self.g, other.g), b: channel(self.b, other.b) }
    }

    /// Relative luminance in 0..=255 (ITU-R BT.709 weights).
    pub fn luminance(&self) -> u8 {
        ((self.r as u32 * 2126 + self.g as u32 * 7152 + self.b as u32 * 722) / 10_000) as u8
    }
}

impl fmt::Display for Rgb {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "#{:02x}{:02x}{:02x}", self.r, self.g, self.b)
    }
}
```

### Step 1: the default run

```
cargo kani autoharness -Z autoharness
```

```text
| Crate     | Skipped Function    | Reason for Skipping                                  |
| tinycolor | Rgb::from_short_hex | Requires --bounded-arguments for argument(s) s: &str |

Failed Checks: attempt to subtract with overflow
 File: "src/lib.rs", line 24, in Rgb::mix::{closure#0}

| Crate     | Selected Function               | Kind of Automatic Harness | Verification Result |
| tinycolor | <Rgb as std::fmt::Display>::fmt | #[kani::proof]            | Success             |
| tinycolor | Rgb::luminance                  | #[kani::proof]            | Success             |
| tinycolor | Rgb::mix                        | #[kani::proof]            | Failure             |
```

The first run gives us three results without writing any proof harnesses:

- `Rgb::luminance` and the `Display` implementation verify for every possible color.
- `Rgb::mix` fails with an overflow, because nothing stops a caller from passing a `weight` above 100, and then `100 - w` goes below zero.
- `Rgb::from_short_hex` is skipped, because it takes a `&str`.

For `Rgb::mix`, the harness AutoHarness generated is equivalent to this handwritten one:

```rust
#[kani::proof]
fn check_mix() {
    let color: Rgb = kani::any();
    let other: Rgb = kani::any();
    let weight: u8 = kani::any();
    color.mix(&other, weight);
}
```

`Rgb` has no `kani::Arbitrary` implementation, so AutoHarness builds each `Rgb` field by field, with any `u8` for `r`, `g` and `b`. A handwritten version would need `#[derive(kani::Arbitrary)]` on `Rgb`. Because `weight` can be any `u8`, Kani reaches the overflow for every weight above 100.

### Step 2: state the precondition

The intended range for `weight` is `0..=100`. We can express that as a contract so Kani verifies the function for valid weights:

```rust
#[cfg_attr(kani, kani::requires(weight <= 100))]
pub fn mix(&self, other: &Rgb, weight: u8) -> Rgb {
```

Contracts are still unstable, so rerun with `-Z function-contracts`:

```
cargo kani autoharness -Z autoharness -Z function-contracts
```

AutoHarness now verifies the contract of `mix` instead of the function alone:

```text
| Crate     | Selected Function | Kind of Automatic Harness   | Verification Result |
| tinycolor | Rgb::mix          | #[kani::proof_for_contract] | Success             |
```

As with [`read_first`](#documented-preconditions), the contract also binds callers. Kani now checks `weight <= 100` wherever `mix` is called, including in harnesses AutoHarness generates for other functions, so any caller that can pass a larger weight fails with `Failed Checks: weight <= 100`.

### Step 3: verify the parser on bounded strings

```
cargo kani autoharness -Z autoharness -Z function-contracts --bounded-arguments
```

```text
Failed Checks: This is a placeholder message; Kani doesn't support message formatted at runtime
 File: ".../library/core/src/str/traits.rs", line 337, in core::str::traits::<impl std::slice::SliceIndex<str> for std::range::Range<usize>>::index

| Crate     | Selected Function   | Kind of Automatic Harness | Verification Result |
| tinycolor | Rgb::from_short_hex | #[kani::proof] (bounded)  | Failure             |
```

The four-byte bound is enough to include `"#aé"`. It has three bytes after the `#`, but only two characters. The slice `digits[1..2]` cuts `é` in half and panics, just as it did in `first_char`.

We can fix this by iterating over characters instead of indexing by byte. The revised code also uses `char::to_digit` from the standard library:

```rust
pub fn from_short_hex(s: &str) -> Option<Rgb> {
    let mut digits = s.strip_prefix('#')?.chars();
    let mut channel = || digits.next()?.to_digit(16).map(|v| v as u8 * 17);
    let rgb = Rgb { r: channel()?, g: channel()?, b: channel()? };
    if digits.next().is_some() { None } else { Some(rgb) }
}
```

Rerun the same command, and every function verifies:

```text
| Crate     | Selected Function               | Kind of Automatic Harness   | Verification Result |
| tinycolor | <Rgb as std::fmt::Display>::fmt | #[kani::proof]              | Success             |
| tinycolor | Rgb::from_short_hex             | #[kani::proof] (bounded)    | Success             |
| tinycolor | Rgb::luminance                  | #[kani::proof]              | Success             |
| tinycolor | Rgb::mix                        | #[kani::proof_for_contract] | Success             |

Complete - 4 successfully verified functions, 0 failures, 4 total.
```

These runs found a missing precondition and a Unicode bug without a handwritten harness. There are limits to the results, though. The parser was checked only for strings up to 4 bytes, and the proofs do not establish that the colors returned are *correct*. That would require assertions or postconditions describing the expected outputs.

## Where to go from here

To try AutoHarness on your own crate, start with `cargo kani autoharness -Z autoharness`. Read the skip table first to see which functions were not attempted. Then examine failed checks to distinguish bugs from missing preconditions or inputs that should not occur. Finally, look for `(bounded)` and `(ctor)` markers so you know what each successful result covers.

The [AutoHarness chapter of the Kani Book](https://model-checking.github.io/kani/reference/experimental/autoharness.html) documents the options. The [Verify Rust Std Lib](https://github.com/model-checking/verify-rust-std) project also welcomes contributions that turn automated results into verified contracts. If AutoHarness skips a function you think it should support, or reports a failure you cannot explain, [open an issue](https://github.com/model-checking/kani/issues).

[^proof-harness]: See the [Kani Book documentation on `#[kani::proof]`](https://model-checking.github.io/kani/reference/attributes.html#kaniproof) for an explanation of proof harnesses.

[^supported-checks]: See [Failures that Kani can spot](https://model-checking.github.io/kani/tutorial-kinds-of-failure.html) for supported checks and examples, and [Undefined Behaviour](https://model-checking.github.io/kani/undefined-behaviour.html) for limitations. Run `cargo kani --help` for the complete list of check options.

[^unclassified]: The script looks up each harness by its exact name in a scan of the library's function definitions, and the scan lists generic definitions such as `panicking::begin_panic` without type arguments. When we reran the scan on macOS with the same Kani commit, about 92% of the 4,843 names matched a definition once generic arguments were ignored, although about 40% of those matched more than one candidate. Most of the rest is Kani's own library code and code added by the Verify Rust Std Lib fork. Because the original run was on Linux, these figures are estimates.

[^no-assert-contracts]: The standard library results above do not include these call-site checks. The project's `run-kani.sh` autoharness workflow passes `--no-assert-contracts`, which keeps the contract harnesses but turns off the checks in callers.
