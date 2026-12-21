# Scope-aware duplicate detection

**ZIP-MEMORY-DEDUPLICATION-001 · v1.0 · Owner:** Memory maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/memory/src/deduplication.rs`

## Required implementation behavior

Dedupe exact digest only within same authorization/retention context. Confirm collision using content identity and preserve required links.

## Decision contract

Implement `fn equivalent(&mut self, left: &Record, right: &Record) -> Result<bool, Fault>;` on this module's Decision trait. Import the [shared types and lifecycle](../../DESIGN.md) from `crate::decision`. The shared admission, failure order, ownership and recovery rules apply.

Compare scope and retention before digest lookup. Verify equal bytes for matching digests and retain both witnesses. Treat a digest collision as Corrupt.

## Acceptance

**ZIP-MEMORY-DEDUPLICATION-T01.** Same text under different scope remains distinct.

Use the same payload in workspaces A and B. Expect false before reading payload bytes.

This isolated example checks one local rule. Run the complete case above against the integrated adapter before claiming acceptance.

```rust
#[test]
fn check_equivalent() {
    let key = |workspace| (workspace, "same");
    assert_ne!(key("A"), key("B"));
}
```
