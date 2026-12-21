# Deterministic admitted provider routing

**ZIP-PROVIDERS-ROUTING-001 · v1.0 · Owner:** Providers maintainers. **Maturity:** D4 candidate for the decision below. Integration and independent review remain open.

**Planned source:** `crates/providers/src/routing.rs`

## Required implementation behavior

Filter by live policy, destination and data class, qualified capability and lease, then apply configured priority and stable tie-break.

## Decision and ownership

Prefer eligible local candidates then configured ordinal and stable provider and model IDs. Empty selection returns ProviderMissing.

Apply the [component decision rules](../../DESIGN.md#decision-rules) before acting on the result. The local enum records the first matching branch. The executable examples use synthetic observations.

```rust
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Decision {
    Rank,
    Denied,
    Unsupported,
    Budget,
}
pub(crate) fn eligible(
    grant_live: bool,
    destination_ok: bool,
    data_ok: bool,
    qualified: bool,
    lease_live: bool,
) -> Decision {
    if !grant_live || !destination_ok || !data_ok {
        return Decision::Denied;
    }
    if !qualified {
        return Decision::Unsupported;
    }
    if !lease_live {
        return Decision::Budget;
    }
    Decision::Rank
}
#[test]
fn check_eligible() {
    assert_eq!(eligible(true, true, true, true, true), Decision::Rank);
    assert_eq!(eligible(false, true, true, true, true), Decision::Denied);
}
```

## Acceptance

**ZIP-PROVIDERS-ROUTING-T01.** Configured provider outside grant excluded before transmission.
