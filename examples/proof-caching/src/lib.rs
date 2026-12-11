// Example for the Proof Caching project page.
// There is no flag to enable: the point is what happens on the SECOND run.
//   cargo kani            # cold: compiles the crate, then verifies
//   cargo kani            # warm: reuses the build, just verifies
pub fn checked_mid(a: u32, b: u32) -> u32 {
    a + (b - a) / 2
}

#[kani::proof]
fn check_checked_mid() {
    let a: u32 = kani::any();
    let b: u32 = kani::any_where(|v: &u32| *v >= a);
    let m = checked_mid(a, b);
    assert!(m >= a && m <= b, "midpoint lies within the range");
}
