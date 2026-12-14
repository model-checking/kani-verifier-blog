// Example for the LLBC Backend project page.
// Translate to LLBC with:
//   cargo kani -Z lean --print-llbc
pub fn max_of(a: u32, b: u32) -> u32 {
    if a > b { a } else { b }
}

#[kani::proof]
fn check_max_of() {
    let a: u32 = kani::any();
    let b: u32 = kani::any();
    let m = max_of(a, b);
    assert!(m >= a && m >= b);
}
