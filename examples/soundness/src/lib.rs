// Example for the Soundness and Trusted Computing Base project page.
// Kani cannot model inline assembly. Instead of skipping it and reporting a
// proof, it reports a failed check.
//   cargo kani

/// Returns 1 after a spin-loop hint written in assembly.
pub fn after_hint() -> u8 {
    unsafe { std::arch::asm!("nop") };
    1
}

#[kani::proof]
fn check_after_hint() {
    assert_eq!(after_hint(), 1);
}
