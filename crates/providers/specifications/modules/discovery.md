# Read-only scoped provider discovery

**ZIP-PROVIDERS-DISCOVERY-001 · v1.0 · Owner:** Providers maintainers. **Maturity:** D4 candidate for the decision below. Integration and independent review remain open.

**Planned source:** `crates/providers/src/discovery.rs`

## Required implementation behavior

Enumerate only approved catalog or local adapters under bounded budget and scope; advertise qualified/unqualified separately.

## Decision and ownership

Enumerate by stable adapter ID and return an epoch-bound cursor. Discovery never activates an adapter.

Apply the [component decision rules](../../DESIGN.md#decision-rules) before acting on the result. The local enum records the first matching branch. The executable examples use synthetic observations.

```rust
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Decision {
    Describe,
    Denied,
    Offline,
    Partial,
}
pub(crate) fn enumerate(approved: bool, remote: bool, online: bool, remaining: u64) -> Decision {
    if !approved {
        return Decision::Denied;
    }
    if remote && !online {
        return Decision::Offline;
    }
    if remaining == 0 {
        return Decision::Partial;
    }
    Decision::Describe
}
#[test]
fn check_enumerate() {
    assert_eq!(enumerate(true, false, false, 1), Decision::Describe);
    assert_eq!(enumerate(true, true, false, 1), Decision::Offline);
}
```

## Acceptance

**ZIP-PROVIDERS-DISCOVERY-T01.** Discovering remote service never authorizes using it.
