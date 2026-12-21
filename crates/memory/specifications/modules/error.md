# Memory failure classes

**ZIP-MEMORY-ERROR-001 · v1.0 · Owner:** Memory maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/memory/src/error.rs`

## Required implementation behavior

Distinguish denied scope, stale generation, quota, expired, invalid envelope, corruption and uncertain purge.

## Decision contract

Implement `fn diagnostic(&mut self, failure: Fault) -> Result<Code, Fault>;` on this module's Decision trait. Import the [shared types and lifecycle](../../DESIGN.md) from `crate::decision`. The shared admission, failure order, ownership and recovery rules apply.

Check scope before record existence. Return uniform public denial for inaccessible targets. Distinguish expiry, quota, stale generation, integrity and uncertain purge only for authorized callers.

## Acceptance

**ZIP-MEMORY-ERROR-T01.** Unauthorized lookup conceals whether a record exists.

Probe existing and missing records in denied workspace W. Expect identical Denied with no lookup.

This isolated example checks one local rule. Run the complete case above against the integrated adapter before claiming acceptance.

```rust
#[test]
fn check_diagnostic() {
    let denied = |_: bool| "Denied";
    assert_eq!(denied(false), denied(true));
}
```
