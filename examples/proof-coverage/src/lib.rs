// Example for the Proof Coverage project page.
// Verification SUCCEEDS, but the harness is over-constrained and never reaches
// the second branch. Coverage is what reveals that.
//   cargo kani --coverage -Z source-coverage
pub fn classify(x: u32) -> &'static str {
    if x < 1024 {
        "small"
    } else {
        "large"
    }
}

#[kani::proof]
fn check_classify() {
    let x: u32 = kani::any();
    // Too tight: nothing here ever exercises the `else` branch.
    kani::assume(x < 1024);
    assert!(!classify(x).is_empty());
}
