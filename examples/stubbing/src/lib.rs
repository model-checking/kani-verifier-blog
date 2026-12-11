// Example for the Stubbing project page.
// `current_pid` asks the operating system for a value Kani cannot model.
// Stubbing it with a nondeterministic value lets Kani verify `shard` for
// every possible process id.
//   cargo kani -Z stubbing
fn current_pid() -> u32 {
    std::process::id()
}

/// Picks which of `num_shards` shards this process writes to.
pub fn shard(num_shards: u32) -> u32 {
    current_pid() % num_shards
}

#[cfg(kani)]
fn any_pid() -> u32 {
    kani::any()
}

#[kani::proof]
fn check_shard_without_stub() {
    let n: u32 = kani::any();
    kani::assume(n > 0);
    assert!(shard(n) < n);
}

#[kani::proof]
#[kani::stub(current_pid, any_pid)]
fn check_shard() {
    let n: u32 = kani::any();
    kani::assume(n > 0);
    assert!(shard(n) < n);
}
