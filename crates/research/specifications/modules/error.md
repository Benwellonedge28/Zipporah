# Research evidence failure classes

**ZIP-RESEARCH-ERROR-001 · v1.0 · Owner:** Research maintainers. **Maturity:** D4 candidate for the internal decision. Integration and independent review remain open.

**Planned source:** `crates/research/src/error.rs`

## Required implementation behavior

Distinguish denied destination, unavailable source, oversized payload, stale citation, contradictory evidence and incomplete scope.

## Internal decision

Use the shared types, bounds, failure ordering and ownership rules in the [crate design](../../DESIGN.md). The proposed module interface is

`pub(crate) trait ErrorDecision { fn classify(&self, denied: bool, offline: bool, bytes: u64, observed: bool, intact: bool) -> core::result::Result<Option<Fault>, Fault>; }`

Classify in order of denial, prohibited network, byte excess, unavailable observation and digest mismatch. Preserve contradictions as claim status in comparison.

## Acceptance

**ZIP-RESEARCH-ERROR-T01.** Failed retrieval never becomes a directly observed citation.

Set observed and intact false with policy allowing fetch. Expect Some(SourceUnavailable) and no citation.

Isolated predicate example for this fixture

```rust
#[test]
fn error_case() {
    let status = |seen: bool, intact: bool| {
        if !seen {
            "unavailable"
        } else if !intact {
            "corrupt"
        } else {
            "ok"
        }
    };
    assert_eq!(status(false, false), "unavailable");
}
```
