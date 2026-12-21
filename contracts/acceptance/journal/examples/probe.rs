#![forbid(unsafe_code)]
//! Reproducible boundary fuzzing and an informational release-mode benchmark.
use foundation::{
    limits::{Limit, Usage},
    types::version::Version,
};
use std::{hint::black_box, time::Instant};

fn fuzz(mut state: u64) {
    let mut draw = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    for i in 0..100_000 {
        let cap = draw();
        let used = draw().min(cap);
        let mut usage = Usage::new(Limit::inclusive(cap), used).unwrap();
        let amount = match i % 4 {
            0 => cap - used,
            1 => 0,
            2 => (cap - used).saturating_add(1),
            _ => draw(),
        };
        let accepted = usage.charge(amount).is_ok();
        assert_eq!(
            accepted,
            u128::from(used) + u128::from(amount) <= u128::from(cap)
        );
        assert_eq!(
            usage.remaining(),
            if accepted {
                cap - used - amount
            } else {
                cap - used
            }
        );
        let mut sample =
            format!("{}.{}.{}", draw() as u16, draw() as u16, draw() as u16).into_bytes();
        if i % 2 == 0 {
            let index = draw() as usize % sample.len();
            sample[index] = draw() as u8;
        }
        let text = String::from_utf8_lossy(&sample);
        let parsed = Version::parse(&text);
        let valid = text.split('.').count() == 3
            && text
                .split('.')
                .all(|s| s.parse::<u16>().is_ok_and(|x| x.to_string() == s));
        assert_eq!(parsed.is_ok(), valid, "case {i}");
    }
}
fn main() {
    let mut args = std::env::args().skip(1);
    match args.next().as_deref() {
        Some("fuzz") => {
            let seed = args.next().expect("seed").parse::<u64>().unwrap();
            assert_ne!(seed, 0);
            println!("seed={seed}");
            fuzz(seed);
        }
        Some("bench") => {
            println!("sample,operations,nanoseconds");
            for i in 0..10 {
                let start = Instant::now();
                for _ in 0..100_000 {
                    black_box(Version::parse(black_box("65535.32.1")).unwrap());
                }
                println!("{i},100000,{}", start.elapsed().as_nanos());
            }
        }
        _ => panic!("expected fuzz SEED or bench"),
    }
}
