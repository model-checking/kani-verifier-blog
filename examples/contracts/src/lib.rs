// Example for the Code Contracts project page.
// Verify with:
//   cargo kani -Z function-contracts -Z loop-contracts
#![cfg_attr(kani, feature(stmt_expr_attributes), feature(proc_macro_hygiene))]

/// Sums `1..=n`, specified by a function contract and a loop contract.
///
/// - `requires`/`ensures` are the function contract: the precondition keeps the
///   arithmetic in range, the postcondition pins the result to the closed form.
/// - `loop_invariant` is what lets Kani abstract the loop instead of unwinding it
///   `n` times, so the proof covers every `n` in range rather than small ones.
/// - `loop_decreases` names a measure that strictly decreases, proving the loop
///   terminates and turning a partial proof into a total one.
#[kani::requires(n <= 10_000)]
#[kani::ensures(|result| *result == n * (n + 1) / 2)]
pub fn sum_to(n: u32) -> u32 {
    let mut total = 0;
    let mut remaining = n;

    #[kani::loop_invariant(remaining <= n
        && total == n * (n + 1) / 2 - remaining * (remaining + 1) / 2)]
    #[kani::loop_decreases(remaining)]
    while remaining > 0 {
        total += remaining;
        remaining -= 1;
    }

    total
}

#[kani::proof_for_contract(sum_to)]
fn check_sum_to() {
    let n: u32 = kani::any();
    sum_to(n);
}
