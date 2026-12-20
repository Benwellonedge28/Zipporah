//! Single-threaded reference measurements. No test harness runs in this process.
#![forbid(unsafe_code)]
use foundation::{
    prelude::{Digest, FoundationError::LimitExceeded, Limit},
    types::bounded::BoundedBytes,
};
use stats_alloc::{Region, StatsAlloc, INSTRUMENTED_SYSTEM};
use std::{alloc::System, hint::black_box};
#[global_allocator]
static GLOBAL: &StatsAlloc<System> = &INSTRUMENTED_SYSTEM;
fn main() {
    let data = black_box([0, 255]);
    let region = Region::new(GLOBAL);
    let accepted = BoundedBytes::try_copy(&data, Limit::inclusive(2)).unwrap();
    let positive = region.change();
    assert!(positive.allocations >= 1);
    assert_eq!(black_box(accepted).into_vec(), data);
    let region = Region::new(GLOBAL);
    let denied = black_box(BoundedBytes::try_copy(&data, Limit::inclusive(1)));
    let empty = BoundedBytes::try_copy(&[], Limit::inclusive(0)).unwrap();
    let delta = region.change();
    assert_eq!(denied.err(), Some(LimitExceeded));
    assert!(empty.as_slice().is_empty());
    assert_eq!((delta.allocations, delta.reallocations), (0, 0));
    println!(
        "FND-BND-T01 control={} denied+empty=0",
        positive.allocations
    );
    let mut seed = 47u64;
    let region = Region::new(GLOBAL);
    for _ in 0..4096 {
        let bytes = std::array::from_fn(|_| {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            (seed >> 56) as u8
        });
        let d = Digest::from_sha256(black_box(bytes));
        let mut wire = [0; 71];
        d.write_tagged(&mut wire);
        assert_eq!(
            Digest::parse(std::str::from_utf8(black_box(&wire)).unwrap()),
            Ok(d)
        );
        wire[70] = b'G';
        assert!(Digest::parse(std::str::from_utf8(black_box(&wire)).unwrap()).is_err());
    }
    let delta = region.change();
    assert_eq!((delta.allocations, delta.reallocations), (0, 0));
    println!("FND-DIG-T04 4096 round trips and malformed inputs, 0 allocations");
}
