// Example for the Uninitialized Memory Checks project page.
// `last_byte` reads a byte it may never have written. Default Kani treats the
// uninitialized byte as an arbitrary value and verifies the harness;
// `-Z uninit-checks` reports the read as undefined behavior.
//   cargo kani
//   cargo kani -Z uninit-checks
use std::alloc::{alloc, dealloc, Layout};

/// Writes `fill` into the first `n` bytes of a new 4-byte buffer and returns
/// the buffer's last byte.
pub fn last_byte(n: usize, fill: u8) -> u8 {
    let layout = Layout::new::<[u8; 4]>();
    unsafe {
        let buf = alloc(layout);
        let mut i = 0;
        while i < n && i < 4 {
            *buf.add(i) = fill;
            i += 1;
        }
        // Bug: assumes all four bytes were written.
        let last = *buf.add(3);
        dealloc(buf, layout);
        last
    }
}

#[kani::proof]
#[kani::unwind(5)]
fn check_last_byte() {
    let n: usize = kani::any();
    kani::assume(n <= 4);
    last_byte(n, 7);
}
