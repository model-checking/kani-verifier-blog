# Project-page examples

Each directory here is a small crate backing the **Example** section of a page under `_projects/`.
The output shown on those pages is real output from these crates, not illustrative text.

| Directory | Project page | Run with |
|---|---|---|
| `autoharness/` | AutoHarness | `cargo kani autoharness -Z autoharness` |
| `contracts/` | Code Contracts | `cargo kani -Z function-contracts -Z loop-contracts` |
| `concrete-playback/` | Concrete Playback | `cargo kani -Z concrete-playback --concrete-playback=print` |
| `proof-coverage/` | Proof Coverage | `cargo kani --coverage -Z source-coverage` |
| `c-ffi/` | C FFI Support | `cargo kani -Z c-ffi --c-lib clamp.c` |
| `proof-caching/` | Proof Caching | `cargo kani` (twice — the point is the second run) |
| `llbc-backend/` | LLBC Backend | `cargo kani -Z lean --print-llbc` (see below) |
| `stubbing/` | Stubbing | `cargo kani -Z stubbing` |
| `uninit-checks/` | Uninitialized Memory Checks | `cargo kani`, then `cargo kani -Z uninit-checks` |
| `valid-value-checks/` | Valid Value Checks | `cargo kani`, then `cargo kani -Z valid-value-checks` |
| `verification-engines/` | Verification Engines | `cargo kani` |
| `soundness/` | Soundness and Trusted Computing Base | `cargo kani` |

Verified against **Kani 0.68.0 / CBMC 6.11.0**.

## Some examples are deliberately not "passing"

- `concrete-playback/` **must fail**. The artifact under test is the unit test Kani generates from
  the counterexample, which only exists when a check fails.
- `autoharness/` reports one success and one failure on purpose: `increment` overflows at `u8::MAX`,
  which is the bug autoharness is meant to find without a hand-written harness.
- `stubbing/` has one harness without the stub, which fails on `getpid`, and one with it, which
  verifies.
- `uninit-checks/` and `valid-value-checks/` verify by default and **must fail** with their `-Z`
  flag. The difference between the two runs is what each page demonstrates.
- `soundness/` **must fail**: Kani reports inline assembly as unsupported instead of claiming a proof.

`uninit-checks/` uses raw allocation rather than slicing its input on purpose. In Kani 0.68.0,
`-Z uninit-checks` crashes the compiler on code that reaches a function pointer, and the formatted
panic message of a slice bounds check is enough to trigger that.

## `llbc-backend/` cannot run on a released Kani

The LLBC backend is a compile-time Cargo feature of `kani-compiler` (`llbc`) and is not in its
default feature set, so published binaries do not include it. `-Z lean` on Kani 0.68.0 fails with
`invalid value 'llbc' for '--backend <BACKEND>'`. Running it means building Kani from source with
`--features llbc` and the `charon` submodule, as upstream's `scripts/kani-llbc-regression.sh` does.

`verify.sh` asserts that this is *still* true, so that if the backend ever ships by default, CI tells
us to update the page rather than leaving a stale claim up.

## Running them all

```bash
./examples/verify.sh
```

This checks the specific claim each page makes — that the coverage example reports an `UNCOVERED`
region, that the playback example emits a unit test, that a second `cargo kani` run does not
recompile — rather than just that Kani exited cleanly. CI runs it on pull requests that touch
`examples/` or `_projects/`, and weekly so that a new Kani release surfaces here first.

Install Kani with:

```bash
cargo install --locked kani-verifier@0.68.0 && cargo-kani setup
```
