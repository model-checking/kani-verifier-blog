// Example for the Verification Engines project page.
// The same property, checked with two of the SAT solvers that Kani can hand
// CBMC's formula to.
//   cargo kani

/// Multiplies two 8-bit values with shifts and additions.
pub fn mul_shift_add(a: u8, b: u8) -> u16 {
    let mut acc: u16 = 0;
    for i in 0..8 {
        if (b >> i) & 1 == 1 {
            acc += (a as u16) << i;
        }
    }
    acc
}

#[kani::proof]
#[kani::unwind(9)]
#[kani::solver(minisat)]
fn check_mul_minisat() {
    let (a, b): (u8, u8) = (kani::any(), kani::any());
    assert_eq!(mul_shift_add(a, b), a as u16 * b as u16);
}

#[kani::proof]
#[kani::unwind(9)]
#[kani::solver(cadical)]
fn check_mul_cadical() {
    let (a, b): (u8, u8) = (kani::any(), kani::any());
    assert_eq!(mul_shift_add(a, b), a as u16 * b as u16);
}
