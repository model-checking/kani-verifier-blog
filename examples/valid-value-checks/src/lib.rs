// Example for the Valid Value Checks project page.
// `decode_flag` turns any byte into a `bool`, but only 0 and 1 are valid
// `bool` values. Default Kani verifies the harness; `-Z valid-value-checks`
// reports the invalid value.
//   cargo kani
//   cargo kani -Z valid-value-checks

/// Decodes a flag byte from a wire format.
pub fn decode_flag(byte: u8) -> bool {
    // Bug: assumes the byte is 0 or 1.
    unsafe { std::mem::transmute::<u8, bool>(byte) }
}

#[kani::proof]
fn check_decode_flag() {
    let byte: u8 = kani::any();
    let _ = decode_flag(byte);
}
