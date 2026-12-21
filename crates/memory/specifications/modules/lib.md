# Scoped memory facade

**ZIP-MEMORY-LIB-001 · v1.0 · Owner:** Memory maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/memory/src/lib.rs`

## Required implementation behavior

Expose scoped record, store, query and lifecycle ports, with default assignment-local storage. Linking performs no background synchronization.

## Decision contract

Implement `fn validate_scope(&mut self, scope: &Scope) -> Result<(), Fault>;` on this module's Decision trait. Import the [shared types and lifecycle](../../DESIGN.md) from `crate::decision`. The shared admission, failure order, ownership and recovery rules apply.

Check identifier shape and required ownership tuple locally. Attach no store, transport or worker through this helper. A structurally valid scope still requires live authorization.

## Acceptance

**ZIP-MEMORY-LIB-T01.** Creating client does not share memory or contact network.

Construct an assignment-local scope with a fail-on-connect adapter. Expect success with zero connection attempts.

This isolated example checks one local rule. Run the complete case above against the integrated adapter before claiming acceptance.

```rust
#[test]
fn check_validate_scope() {
    let valid = |owner: Option<u64>| owner.is_some();
    assert!(valid(Some(1)));
}
```
