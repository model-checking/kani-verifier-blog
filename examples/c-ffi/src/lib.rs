// Example for the C FFI Support project page.
// Verify with:
//   cargo kani -Z c-ffi --c-lib clamp.c
unsafe extern "C" {
    /// Defined in `clamp.c`. Writes through its pointer argument, which is
    /// exactly why an opaque stub would not do: Kani has to see the C body to
    /// know what happened to `value`.
    fn clamp_in_place(value: *mut i32, lo: i32, hi: i32) -> i32;
}

#[kani::proof]
fn check_clamp_in_place() {
    let lo: i32 = kani::any_where(|v: &i32| *v > -1000 && *v < 1000);
    let hi: i32 = kani::any_where(|v: &i32| *v > lo && *v < 1000);
    let mut value: i32 = kani::any_where(|v: &i32| *v > -1000 && *v < 1000);

    let original = value;
    let changed = unsafe { clamp_in_place(&mut value, lo, hi) };

    // The post-state of the C call is what we get to reason about.
    assert!(value >= lo && value <= hi, "result is inside the range");
    assert_eq!(changed != 0, original != value, "report matches the edit");
}
