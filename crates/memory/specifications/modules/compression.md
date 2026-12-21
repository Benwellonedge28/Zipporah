# Bounded memory compression

**ZIP-MEMORY-COMPRESSION-001 · v1.0 · Owner:** Memory maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/memory/src/compression.rs`

## Required implementation behavior

Select eligible payload, preserve metadata, provenance and qualified reversibility where required. Verify result size/digest before replacing view.

## Decision contract

Implement `fn replace(&mut self, original: &Record, encoded: &[u8], codec: Key) -> Result<Record, Fault>;` on this module's Decision trait. Import the [shared types and lifecycle](../../DESIGN.md) from `crate::decision`. The shared admission, failure order, ownership and recovery rules apply.

Verify codec approval, envelope size and round-trip payload digest before staging the replacement reference. Retain original evidence and expiry.

## Acceptance

**ZIP-MEMORY-COMPRESSION-T01.** Compression failure preserves prior verified record.

Flip a byte in the candidate envelope. Expect Corrupt and the original readable record.

This isolated example checks one local rule. Run the complete case above against the integrated adapter before claiming acceptance.

```rust
#[test]
fn check_replace() {
    let replace = |verified: bool| if verified { "new" } else { "old" };
    assert_eq!(replace(false), "old");
}
```
