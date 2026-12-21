# Qualified archive storage

**ZIP-MEMORY-LAYERS-ARCHIVAL-001 · v1.0 · Owner:** Memory maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/memory/src/layers/archival.rs`

## Required implementation behavior

Archive only eligible records under retention and integrity/secrecy rules. Discovery/restoration needs separate scope and verified manifest.

## Decision contract

Implement `fn restore(&mut self, manifest: Key, objects: &[Key], fence: u64) -> Result<Vec<Record>, Fault>;` on this module's Decision trait. Import the [shared types and lifecycle](../../../DESIGN.md) from `crate::decision`. The shared admission, failure order, ownership and recovery rules apply.

Require separate restore grant and a verified manifest. Check every object, current expiry and tombstone floor before exposing a restored generation.

## Acceptance

**ZIP-MEMORY-LAYERS-ARCHIVAL-T01.** Archival manifest missing an object blocks restore.

Remove object B from archive A,B. Require Incomplete and no partially restored A.

This isolated example checks one local rule. Run the complete case above against the integrated adapter before claiming acceptance.

```rust
#[test]
fn check_restore() {
    let objects = ["A"];
    assert!(!["A", "B"].iter().all(|k| objects.contains(k)));
}
```
