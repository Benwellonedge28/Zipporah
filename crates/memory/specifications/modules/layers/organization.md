# Organization-scoped memory

**ZIP-MEMORY-LAYERS-ORGANIZATION-001 · v1.0 · Owner:** Memory maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/memory/src/layers/organization.rs`

## Required implementation behavior

Require explicit organization policy and membership, preserve project exclusions and approved use constraints.

## Decision contract

Implement `fn admit_org(&mut self, organization: Key, project: Key, membership_epoch: u64) -> Result<(), Fault>;` on this module's Decision trait. Import the [shared types and lifecycle](../../../DESIGN.md) from `crate::decision`. The shared admission, failure order, ownership and recovery rules apply.

Verify membership, organization policy, project exclusions and use restrictions against the live epoch. Recheck before export or cache release.

## Acceptance

**ZIP-MEMORY-LAYERS-ORGANIZATION-T01.** Membership withdrawal stops access without widening lower scopes.

Withdraw membership at epoch 4 after a read at 3. Deny replay under 3 with no project fallback.

This isolated example checks one local rule. Run the complete case above against the integrated adapter before claiming acceptance.

```rust
#[test]
fn check_admit_org() {
    let member = |epoch| epoch == 4;
    assert!(!member(3));
}
```
