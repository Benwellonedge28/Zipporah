# Scoped confidentiality envelope

**ZIP-MEMORY-ENCRYPTION-001 · v1.0 · Owner:** Memory maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/memory/src/encryption.rs`

## Required implementation behavior

Use qualified authenticated encryption and scope/version binding. Resolve key reference only in adapter and reject failed verification.

## Decision contract

Implement `fn open(&mut self, record: &Record, envelope: &[u8], key_ref: Key) -> Result<Vec<u8>, Fault>;` on this module's Decision trait. Import the [shared types and lifecycle](../../DESIGN.md) from `crate::decision`. The shared admission, failure order, ownership and recovery rules apply.

Validate tenant and envelope version. Resolve the approved key handle in the adapter. Authenticate scope, record ID, schema and generation as associated data before releasing any bytes. Clear scratch on failure.

## Acceptance

**ZIP-MEMORY-ENCRYPTION-T01.** Encrypted record from another tenant cannot decrypt.

Move an envelope from tenant A to B. Expect denial with zero plaintext and no key material in logs.

This isolated example checks one local rule. Run the complete case above against the integrated adapter before claiming acceptance.

```rust
#[test]
fn check_open() {
    let open = |tenant, owner| tenant == owner;
    assert!(!open("A", "B"));
}
```
