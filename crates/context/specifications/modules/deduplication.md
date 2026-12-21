# Content deduplication with trust

**ZIP-CONTEXT-DEDUPLICATION-001 · v1.0 · Owner:** Context maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/context/src/deduplication.rs`

## Required implementation behavior

Deduplicate only within compatible trust and scope records; retain all required provenance links. Duplicates cannot drop mandatory authority metadata.

## Decision contract

Implement `fn coalesce(&mut self, items: &[Item]) -> Result<Vec<Item>, Fault>;` on this module's Decision trait. Import the [shared types and lifecycle](../../DESIGN.md) from `crate::decision`. The shared admission, failure order, ownership and recovery rules apply.

Group byte-equal items only when class, authority, disclosure and trust agree. Keep the smallest source key, union ordered evidence and retain the required flag if any contributor was required.

## Acceptance

**ZIP-CONTEXT-DEDUPLICATION-T01.** Identical text from policy and untrusted source keeps separate trust identities.

Use bytes X for policy P and source S plus duplicate S with another witness. Expect two items and both witnesses on S.

This isolated example checks one local rule. Run the complete case above against the integrated adapter before claiming acceptance.

```rust
#[test]
fn check_coalesce() {
    let mut v = [(0, "X"), (1, "X"), (1, "X")].to_vec();
    v.dedup();
    assert_eq!(v.len(), 2);
}
```
