# Session-scoped memory

**ZIP-MEMORY-LAYERS-SESSION-001 · v1.0 · Owner:** Memory maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/memory/src/layers/session.rs`

## Required implementation behavior

Bind to authenticated session and expiry; no permanent storage by default. Enforce revocation through live session epoch.

## Decision contract

Implement `fn admit_session(&mut self, session: Key, epoch: u64, expires_ms: u64) -> Result<(), Fault>;` on this module's Decision trait. Import the [shared types and lifecycle](../../../DESIGN.md) from `crate::decision`. The shared admission, failure order, ownership and recovery rules apply.

Match authenticated session identity and revocation epoch before cache lookup. Limit visibility to the earlier of session and record expiry. Drop volatile state at logout.

## Acceptance

**ZIP-MEMORY-LAYERS-SESSION-T01.** Logout makes cached session records inaccessible.

Logout increments epoch 6 to 7. Require denial for cached epoch 6 before payload fetch.

This isolated example checks one local rule. Run the complete case above against the integrated adapter before claiming acceptance.

```rust
#[test]
fn check_admit_session() {
    let valid = |epoch| epoch == 7;
    assert!(!valid(6));
}
```
