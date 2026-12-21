#![forbid(unsafe_code)]
use std::io::Read;
use std::sync::{Barrier, Mutex};
include!(env!("VECTORS"));

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Limits {
    layer: u64,
    items: u64,
    drain: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Snapshot {
    revision: u64,
    authority: u64,
    limits: Limits,
}
struct Store(Mutex<Snapshot>);
impl Store {
    fn new() -> Self {
        Self(Mutex::new(Snapshot {
            revision: 1,
            authority: 1,
            limits: DEFAULTS,
        }))
    }
    fn read(&self) -> Snapshot {
        *self.0.lock().unwrap()
    }
    fn publish(
        &self,
        base: Snapshot,
        next: Limits,
        cancelled: bool,
    ) -> Result<Snapshot, &'static str> {
        let mut active = self.0.lock().unwrap();
        if active.authority != base.authority {
            return Err("revoked");
        }
        if active.revision != base.revision {
            return Err("stale");
        }
        if cancelled {
            return Err("cancelled");
        }
        let revision = base.revision.checked_add(1).ok_or("overflow")?;
        *active = Snapshot {
            revision,
            limits: next,
            ..base
        };
        Ok(*active)
    }
}
// Synthetic normalized layer, three little-endian u64 fields.
fn stage(base: Snapshot, policy: u64, mut input: &[u8]) -> Result<Limits, &'static str> {
    let cap = DEFAULTS.layer.min(policy).min(base.limits.layer);
    if input.len() as u64 > cap {
        return Err("limit");
    }
    let mut buf = [0; 24];
    input.read_exact(&mut buf).map_err(|_| "read")?;
    if !input.is_empty() {
        return Err("trailing");
    }
    let field = |i| u64::from_le_bytes(buf[i..i + 8].try_into().unwrap());
    let next = Limits {
        layer: field(0),
        items: field(8),
        drain: field(16),
    };
    if next.layer == 0 || next.items == 0 || next.drain == 0 || next.drain > i64::MAX as u64 {
        return Err("range");
    }
    Ok(next)
}
fn bytes(l: Limits) -> Vec<u8> {
    [l.layer, l.items, l.drain]
        .into_iter()
        .flat_map(u64::to_le_bytes)
        .collect()
}
#[test]
fn reload_bounds() {
    let store = Store::new();
    let old = store.read();
    let input = bytes(DEFAULTS);
    assert_eq!(stage(old, 23, &input[..]), Err("limit"));
    assert_eq!(stage(old, 24, &input[..23]), Err("read"));
    for l in [
        Limits {
            items: 0,
            ..DEFAULTS
        },
        Limits {
            layer: 0,
            ..DEFAULTS
        },
        Limits {
            drain: 0,
            ..DEFAULTS
        },
        Limits {
            drain: 1 << 63,
            ..DEFAULTS
        },
    ] {
        assert_eq!(stage(old, 24, &bytes(l)[..]), Err("range"));
    }
    let valid = stage(old, 24, &input[..]).unwrap();
    assert_eq!(store.publish(old, valid, true), Err("cancelled"));
    assert_eq!(store.read(), old);
    store.0.lock().unwrap().authority += 1;
    let fresh = store.read();
    assert_eq!(store.publish(old, valid, false), Err("revoked"));
    assert_eq!(store.read(), fresh);
    let small = stage(
        fresh,
        24,
        &bytes(Limits {
            layer: 23,
            ..DEFAULTS
        })[..],
    )
    .unwrap();
    let current = store.publish(fresh, small, false).unwrap();
    assert_eq!(stage(current, 100, &input[..]), Err("limit"));
    assert_eq!(store.read(), current);
}
#[test]
fn competing_writers() {
    let store = Store::new();
    for i in 1..=64 {
        let base = store.read();
        let gate = Barrier::new(3);
        let candidates = [i * 2, i * 2 + 1].map(|n| {
            stage(
                base,
                24,
                &bytes(Limits {
                    layer: 24,
                    items: n,
                    drain: n + 10,
                })[..],
            )
            .unwrap()
        });
        std::thread::scope(|s| {
            let jobs = candidates.map(|next| {
                let gate = &gate;
                let store = &store;
                s.spawn(move || {
                    gate.wait();
                    store.publish(base, next, false)
                })
            });
            gate.wait();
            let observed: Vec<_> = (0..128).map(|_| store.read()).collect();
            let results = jobs.map(|j| j.join().unwrap());
            let winner = store.read();
            assert!(candidates.contains(&winner.limits));
            assert_eq!(winner.revision, base.revision + 1);
            assert!(results.contains(&Ok(winner)) && results.contains(&Err("stale")));
            assert!(observed.iter().all(|x| *x == base || *x == winner));
        });
    }
}
#[derive(Default)]
struct Shutdown {
    accepted: Option<(u64, Snapshot)>,
}
impl Shutdown {
    fn request(
        &mut self,
        s: Snapshot,
        now: u64,
        caller: Option<u64>,
        local: bool,
        max: u64,
    ) -> Option<u64> {
        if !local {
            return None;
        }
        if let Some((end, _)) = self.accepted {
            return Some(end);
        }
        let remaining = caller.map_or(u64::MAX, |end| end.saturating_sub(now));
        let end = now
            .checked_add(remaining.min(s.limits.drain))
            .filter(|n| *n <= max)?;
        self.accepted = Some((end, s));
        Some(end)
    }
}
struct Queue {
    slots: u64,
    bytes: u64,
}
impl Queue {
    fn reserve(&mut self, size: u64) -> bool {
        if self.slots == 0 || size > self.bytes {
            return false;
        }
        self.slots -= 1;
        self.bytes -= size;
        true
    }
}
#[test]
fn queue_reload() {
    let store = Store::new();
    let old = store.read();
    let next = stage(
        old,
        24,
        &bytes(Limits {
            items: 2,
            ..DEFAULTS
        })[..],
    )
    .unwrap();
    store.publish(old, next, false).unwrap();
    for (permit, bytes, count) in [(1, 12, 1), (3, 12, 2), (3, 7, 1), (3, 8, 2), (0, 12, 0)] {
        let mut q = Queue {
            slots: store.read().limits.items.min(permit),
            bytes,
        };
        for _ in 0..count {
            assert!(q.reserve(4))
        }
        assert!(!q.reserve(4));
        assert_eq!(q.bytes, bytes - count * 4);
    }
}
