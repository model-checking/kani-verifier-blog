#!/usr/bin/env bash
# Verifies the examples embedded in the project pages under _projects/.
#
# Each example asserts the specific claim its page makes, not merely that Kani
# ran: the coverage example must report an UNCOVERED region, the concrete
# playback example must FAIL and emit a unit test, and so on. If Kani's
# behaviour changes so that a page becomes wrong, this script fails.
#
# Usage:  ./examples/verify.sh
# Requires: cargo-kani (see KANI_VERSION below)

set -uo pipefail

KANI_VERSION="0.68.0"
cd "$(dirname "$0")"

failures=0
checked=0

# assert_contains <label> <haystack> <needle>
assert_contains() {
  local label=$1 haystack=$2 needle=$3
  if printf '%s' "$haystack" | grep -qF -- "$needle"; then
    echo "  ok: $label"
  else
    echo "  FAIL: $label -- expected to find: $needle"
    failures=$((failures + 1))
  fi
}

# run_example <dir> <args...>; echoes combined output
run_example() {
  local dir=$1; shift
  (cd "$dir" && cargo kani "$@" 2>&1)
}

echo "Verifying project-page examples with Kani ${KANI_VERSION}"
cargo kani --version || { echo "cargo-kani not found"; exit 127; }
echo

# --- Code Contracts -------------------------------------------------------
echo "[contracts] function contract + loop invariant + decreases"
out=$(run_example contracts -Z function-contracts -Z loop-contracts)
assert_contains "contracts verify" "$out" "VERIFICATION:- SUCCESSFUL"
checked=$((checked + 1))

# --- AutoHarness ----------------------------------------------------------
# Expected to report one success and one failure, so the exit code is nonzero
# by design; we assert on the summary table instead.
echo "[autoharness] harnesses generated without #[kani::proof]"
out=$(run_example autoharness autoharness -Z autoharness)
assert_contains "double_or_zero verifies" "$out" "double_or_zero"
assert_contains "increment fails (overflow found)" "$out" "Failure"
assert_contains "no hand-written harnesses" "$out" "No proof harnesses"
checked=$((checked + 1))

# --- Concrete Playback ----------------------------------------------------
# This harness MUST fail; the artifact under test is the generated unit test.
echo "[concrete-playback] counterexample becomes a unit test"
out=$(run_example concrete-playback -Z concrete-playback --concrete-playback=print)
assert_contains "harness fails as intended" "$out" "VERIFICATION:- FAILED"
assert_contains "unit test generated" "$out" "kani_concrete_playback_check_round_trip"
assert_contains "concrete values present" "$out" "let concrete_vals"
checked=$((checked + 1))

# --- Proof Coverage -------------------------------------------------------
echo "[proof-coverage] passing proof with an uncovered branch"
out=$(run_example proof-coverage --coverage -Z source-coverage)
assert_contains "verification succeeds" "$out" "VERIFICATION:- SUCCESSFUL"
assert_contains "over-constrained branch reported" "$out" "UNCOVERED"
checked=$((checked + 1))

# --- C FFI ----------------------------------------------------------------
echo "[c-ffi] reasoning through a call into C"
out=$(run_example c-ffi -Z c-ffi --c-lib clamp.c)
assert_contains "verification succeeds" "$out" "VERIFICATION:- SUCCESSFUL"
assert_contains "checks reach into the C body" "$out" "clamp.c"
checked=$((checked + 1))

# --- Proof Caching --------------------------------------------------------
# The page's claim is that a second run with no edits does not recompile.
echo "[proof-caching] second run reuses the build"
(cd proof-caching && cargo clean -q)
cold=$(run_example proof-caching)
assert_contains "cold run compiles" "$cold" "Compiling"
assert_contains "cold run verifies" "$cold" "VERIFICATION:- SUCCESSFUL"
warm=$(run_example proof-caching)
assert_contains "warm run verifies" "$warm" "VERIFICATION:- SUCCESSFUL"
if printf '%s' "$warm" | grep -qF -- "Compiling"; then
  echo "  FAIL: warm run recompiled -- the Proof Caching page claims it does not"
  failures=$((failures + 1))
else
  echo "  ok: warm run did not recompile"
fi
checked=$((checked + 1))

# --- LLBC Backend ---------------------------------------------------------
# Not runnable here on purpose: the `llbc` Cargo feature of kani-compiler is not
# in the default feature set, so released Kani binaries cannot do -Z lean. The
# page says so explicitly. Assert that this is still the case, so that if it
# ever ships by default we find out and can update the page.
echo "[llbc-backend] expected to be unavailable in a released Kani"
out=$(run_example llbc-backend -Z lean --print-llbc)
if printf '%s' "$out" | grep -qF -- "invalid value 'llbc'"; then
  echo "  ok: -Z lean unavailable, as the page states"
else
  echo "  NOTE: -Z lean behaved differently than documented -- update the LLBC page"
  failures=$((failures + 1))
fi
checked=$((checked + 1))

# --- Stubbing -------------------------------------------------------------
echo "[stubbing] a stub replaces a call Kani cannot model"
out=$(run_example stubbing -Z stubbing)
assert_contains "stub is applied and printed" "$out" "Stub: current_pid -> any_pid"
assert_contains "unstubbed harness reaches getpid" "$out" 'function `getpid` is not currently supported'
assert_contains "one proof, one failure" "$out" "Complete - 1 successfully verified harnesses, 1 failures, 2 total."
checked=$((checked + 1))

# --- Uninitialized Memory Checks ------------------------------------------
# The page's claim: the default run verifies, -Z uninit-checks reports the read.
echo "[uninit-checks] uninitialized read is only reported with -Z uninit-checks"
out=$(run_example uninit-checks)
assert_contains "default run verifies" "$out" "VERIFICATION:- SUCCESSFUL"
out=$(run_example uninit-checks -Z uninit-checks)
assert_contains "uninitialized read reported" "$out" 'Reading from an uninitialized pointer of type `u8`'
assert_contains "verification fails" "$out" "VERIFICATION:- FAILED"
checked=$((checked + 1))

# --- Valid Value Checks ---------------------------------------------------
echo "[valid-value-checks] invalid bool is only reported with -Z valid-value-checks"
out=$(run_example valid-value-checks)
assert_contains "default run has nothing to check" "$out" "0 of 0 failed"
out=$(run_example valid-value-checks -Z valid-value-checks)
assert_contains "invalid bool reported" "$out" 'Invalid value of type `bool`'
assert_contains "verification fails" "$out" "VERIFICATION:- FAILED"
checked=$((checked + 1))

# --- Verification Engines -------------------------------------------------
echo "[verification-engines] the same property with two SAT solvers"
out=$(run_example verification-engines)
assert_contains "MiniSAT used" "$out" "Solving with MiniSAT"
assert_contains "CaDiCaL used" "$out" "Solving with CaDiCaL"
assert_contains "both harnesses verify" "$out" "Complete - 2 successfully verified harnesses, 0 failures, 2 total."
checked=$((checked + 1))

# --- Soundness and TCB ----------------------------------------------------
# The page's claim: Kani reports a failure for code it cannot model, not a proof.
echo "[soundness] unsupported inline assembly fails instead of verifying"
out=$(run_example soundness)
assert_contains "inline assembly reported as unsupported" "$out" "InlineAsm is not currently supported by Kani"
assert_contains "verification fails" "$out" "VERIFICATION:- FAILED"
checked=$((checked + 1))

echo
echo "-----------------------------------------------"
if [ "$failures" -eq 0 ]; then
  echo "All $checked examples match their project pages."
  exit 0
else
  echo "$failures assertion(s) failed across $checked examples."
  exit 1
fi
