// Example for the AutoHarness project page.
// No #[kani::proof] anywhere: Kani generates the harnesses itself.
//   cargo kani autoharness -Z autoharness

/// Safe for every input.
pub fn double_or_zero(x: u8) -> u8 {
    if x > 127 { 0 } else { x * 2 }
}

/// Panics on `u8::MAX`, and autoharness finds it without a hand-written harness.
pub fn increment(x: u8) -> u8 {
    x + 1
}
