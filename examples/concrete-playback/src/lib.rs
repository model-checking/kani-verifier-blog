// Example for the Concrete Playback project page.
// This harness is MEANT TO FAIL: the point is the unit test Kani generates from
// the counterexample.
//   cargo kani -Z concrete-playback --concrete-playback=print
pub fn round_trip(x: u8) -> u8 {
    x / 2 * 2
}

#[kani::proof]
fn check_round_trip() {
    let x: u8 = kani::any();
    assert_eq!(round_trip(x), x, "halving then doubling should be lossless");
}
