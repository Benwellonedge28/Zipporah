# Scoped model discovery

**ZIP-MODELS-DISCOVERY-001 · v1.0 · Owner:** Models maintainers. **Maturity:** D4 candidate for the decision below. Integration and independent review remain open.

**Planned source:** `crates/models/src/discovery.rs`

## Required implementation behavior

Read only approved roots/catalogs under finite budget and record partial candidate scan. Discovery does not load, download or trust model metadata.

## Decision and ownership

Scan approved roots in normalized path order under entry and byte bounds. Emit only candidate references and a scoped continuation cursor. Revalidate the catalog generation before continuing.

Apply the [component decision rules](../../DESIGN.md#decision-rules) before acting on the result. The local enum records the first matching branch. The executable examples use synthetic observations.

```rust
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Decision {
    Inspect,
    Denied,
    Offline,
    Partial,
}
pub(crate) fn scan(
    root_allowed: bool,
    remote: bool,
    online: bool,
    remaining_items: u64,
) -> Decision {
    if !root_allowed {
        return Decision::Denied;
    }
    if remote && !online {
        return Decision::Offline;
    }
    if remaining_items == 0 {
        return Decision::Partial;
    }
    Decision::Inspect
}
#[test]
fn check_scan() {
    assert_eq!(scan(true, false, false, 1), Decision::Inspect);
    assert_eq!(scan(true, true, false, 1), Decision::Offline);
    assert_eq!(scan(true, false, false, 0), Decision::Partial);
}
```

## Acceptance

**ZIP-MODELS-DISCOVERY-T01.** Offline catalog inspection performs no external fetch.
