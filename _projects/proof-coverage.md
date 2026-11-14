---
title: Proof Coverage
layout: project
summary: "Report what a proof actually exercised, so a passing harness cannot quietly verify less than you think."
status: Experimental
leads: 'None yet — <a href="#get-involved">looking for a lead</a>'
milestone: https://github.com/model-checking/kani/milestone/32
milestone_title: Coverage reports
---
## Overview

Proof coverage reports which parts of your code a proof harness actually reached. Running
`cargo kani --coverage -Z source-coverage` verifies the harness and then reports coverage per source
region, and the `kani-cov` tool aggregates those results across harnesses into a report.

## Motivation

A green check mark from a verifier is a strong claim, but it is a claim about the harness, not about
the code. If a harness constrains its inputs too tightly, Kani will faithfully verify the narrow
case it was given and report success — and nothing in that output tells you how much of the function
was never considered.

The Kani Book's tutorial has a clean illustration: a harness for `estimate_size` that assumes
`x < 4096` covers the whole function, but tighten it to `x < 2048` and one line stops being covered.
Verification still passes. The proof became weaker and the result looked identical. This failure mode
gets worse as proofs grow, because `assume` statements and preconditions accumulate, and any one of
them can silently exclude a branch.

Coverage is the feedback loop that catches this. It is worth being precise about what it means here:
this is not test coverage. A covered region is one that symbolic execution could reach under the
harness's constraints, which is a stronger statement than a single concrete test run passing
through it — and an uncovered region is a direct pointer at an assumption that may be too strong.

## Goals

- Report coverage that maps correctly onto source. Regions must correspond to code that exists, use
  absolute paths, and include mappings for all source code rather than only instrumented parts.
- Never crash. Coverage runs over the same data as verification, and failures in reporting should not
  take down a proof that otherwise succeeded.
- Avoid misleading results. Rust's own coverage instrumentation makes assumptions that do not hold
  under verification — for instance that function calls never panic — and `match` arms and block
  ends have historically produced confusing output.
- Export to well-supported formats such as LCOV and GCOV, so coverage data flows into the tools and
  CI dashboards teams already use.
- Document `kani-cov`, which is currently undocumented.
- Go beyond line coverage toward reporting which assumptions a successful proof actually depends on.
- Understand and limit the performance cost of enabling coverage.

## Current Work

Source-based coverage is experimental and enabled with `-Z source-coverage`. Active and completed
work is tracked in the [Coverage reports milestone](https://github.com/model-checking/kani/milestone/32)
and [issue #2795](https://github.com/model-checking/kani/issues/2795); refer to those for current
status rather than this page.

## Resources

- [Coverage](https://model-checking.github.io/kani/reference/experimental/coverage.html) in the Kani Book
- [RFC 0008: Line Coverage](https://model-checking.github.io/kani/rfc/rfcs/0008-line-coverage.html)
- [RFC 0011: Source Coverage](https://model-checking.github.io/kani/rfc/rfcs/0011-source-coverage.html)
- [Issue #2795: Adding support for code coverage](https://github.com/model-checking/kani/issues/2795)
- [Coverage reports GitHub milestone](https://github.com/model-checking/kani/milestone/32)

## Get Involved

This project does not currently have a lead, and we would welcome one. It is unusually approachable
for a verification project, because a good part of the work is in the `kani-cov` tool and in output
formats rather than in the solver — and documenting `kani-cov` is an open issue that needs no
compiler knowledge at all.

- Run coverage on your own proofs and report results that look wrong or confusing as
  [GitHub issues](https://github.com/model-checking/kani/issues). Regions reported as uncovered that
  you believe are reachable, or the reverse, are the most useful reports.
- Pick up or comment on work in the [Coverage reports milestone](https://github.com/model-checking/kani/milestone/32).
- Read the [Kani developer documentation](https://model-checking.github.io/kani/dev-documentation.html) before contributing.
- See [Contact]({{ "/contact/" | relative_url }}) for where to discuss, including if you would like to lead this effort.
