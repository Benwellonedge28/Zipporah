# Index recovery and durable manifests

**ZIP-SEARCH-PERSISTENCE-001 · v1.0 · Owner:** Search maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/search/src/persistence.rs`

## Required implementation behavior

Persist immutable index manifest and verified artifact refs, recover last complete generation, rebuild explicitly on corruption.

## Decision contract

Implement `fn recover(&mut self, active: Key, manifests: &[Manifest]) -> Result<Manifest, Fault>;` on this module's Decision trait. Import the [shared types and lifecycle](../../DESIGN.md) from `crate::decision`. The shared admission, failure order, ownership and recovery rules apply.

Read the committed root and verify its complete artifact closure. Ignore newer uncommitted staging. Quarantine corrupt active data and request an explicit rebuild under fresh authorization.

## Acceptance

**ZIP-SEARCH-PERSISTENCE-T01.** Interrupted publish leaves prior complete index active.

Crash with active 2 and staged 3. Reopen 2. Corrupt a referenced shard of 2 and expect Corrupt instead of fallback.

This isolated example checks one local rule. Run the complete case above against the integrated adapter before claiming acceptance.

```rust
#[test]
fn check_recover() {
    let committed = [(2, true), (3, false)].into_iter().filter(|p| p.1).max();
    assert_eq!(committed, Some((2, true)));
}
```
