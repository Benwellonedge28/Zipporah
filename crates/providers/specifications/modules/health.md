# Bounded health observation

**ZIP-PROVIDERS-HEALTH-001 · v1.0 · Owner:** Providers maintainers. **Maturity:** D4 candidate for the decision below. Integration and independent review remain open.

**Planned source:** `crates/providers/src/health.rs`

## Required implementation behavior

Use authorized probes, deadlines and minimal evidence. Report last observed status separately from declared capability; no auto-fallback.

## Decision and ownership

Record timestamp and bounded status only. Expired observations become unknown.

Apply the [component decision rules](../../DESIGN.md#decision-rules) before acting on the result. The local enum records the first matching branch. The executable examples use synthetic observations.

```rust
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Decision {
    ProbeOnce,
    Denied,
    Offline,
    Expired,
}
pub(crate) fn probe(approved: bool, external: bool, online: bool, remaining_ms: u64) -> Decision {
    if !approved {
        return Decision::Denied;
    }
    if external && !online {
        return Decision::Offline;
    }
    if remaining_ms == 0 {
        return Decision::Expired;
    }
    Decision::ProbeOnce
}
#[test]
fn check_probe() {
    assert_eq!(probe(true, false, false, 5), Decision::ProbeOnce);
    assert_eq!(probe(true, true, false, 5), Decision::Offline);
}
```

## Acceptance

**ZIP-PROVIDERS-HEALTH-T01.** Offline profile blocks external probe.
