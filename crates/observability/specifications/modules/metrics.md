# Finite metrics series

**ZIP-OBSERVABILITY-METRICS-001 · v1.0 · Owner:** Observability maintainers. **Maturity:** D4 candidate for the local decision below. Integration and independent review remain open.

**Planned source:** `crates/observability/src/metrics.rs`

## Required implementation behavior

Use approved dimensions, configured cardinality and bounded queues. Separate actual measurement from estimate and drop excess with counters.

## Local decision v1

Normalize approved labels before key lookup. Reserve a series only on a new key under the same lock and count rejected samples.

Supply finite administrative ceilings for distinct active series, queued samples and retained encoded bytes at composition. These are required adapter policy inputs, without implicit defaults or invented profile keys. Intersect each with the live lease. Bind each policy to its workspace, administrative owner, revision and expiry. Reject a stale revision or expired policy before reserving. Missing policy, zero capacity or overflow disables admission. The example uses two synthetic capacity profiles.

Reserve all dimensions under the same scoped registry lock. Charge encoded sample bytes including label storage before insertion. On refusal leave the registry and queue unchanged and increment a fixed saturating drop counter. Release queued counts and bytes on drain or discard. Charge retained series metadata separately until eviction. On policy shrink deny additions until usage fits. Audit bypasses this lossy queue.

```rust
#[derive(Clone, Copy)]
struct Limits {
    series: u64,
    samples: u64,
    bytes: u64,
}
fn admit(
    policy: Option<Limits>,
    lease: Limits,
    used: Limits,
    known: bool,
    sample_bytes: u64,
) -> Option<Limits> {
    let policy = policy?;
    let next = Limits {
        series: used.series.checked_add(u64::from(!known))?,
        samples: used.samples.checked_add(1)?,
        bytes: used.bytes.checked_add(sample_bytes)?,
    };
    (sample_bytes > 0
        && next.series > 0
        && next.series <= policy.series.min(lease.series)
        && next.samples <= policy.samples.min(lease.samples)
        && next.bytes <= policy.bytes.min(lease.bytes))
    .then_some(next)
}
#[test]
fn example() {
    let small = Limits {
        series: 3,
        samples: 2,
        bytes: 8,
    };
    let large = Limits {
        series: 8,
        samples: 4,
        bytes: 16,
    };
    let used = Limits {
        series: 3,
        samples: 1,
        bytes: 5,
    };
    assert!(admit(None, large, used, true, 3).is_none());
    for (policy, lease) in [(small, large), (large, small)] {
        assert!(admit(Some(policy), lease, used, false, 3).is_none());
        let full = admit(Some(policy), lease, used, true, 3).unwrap();
        assert_eq!((full.series, full.samples, full.bytes), (3, 2, 8));
        assert!(admit(Some(policy), lease, full, true, 1).is_none());
        assert!(admit(Some(policy), lease, used, true, 4).is_none());
        assert!(admit(Some(policy), lease, used, true, u64::MAX).is_none());
    }
    assert_eq!(admit(Some(large), large, used, false, 4).unwrap().series, 4);
}
```

## Acceptance

**ZIP-OBSERVABILITY-METRICS-T01.** High cardinality tags do not exceed configured series budget.
