# Versioned owner approval

**ZIP-EVOLUTION-APPROVAL-001 · v1.0 · Owner:** Evolution maintainers. **Maturity:** D4 candidate for the internal decision. Integration and independent review remain open.

**Planned source:** `crates/evolution/src/approval.rs`

## Required implementation behavior

Bind reviewed candidate, exact effect, expiry and additional privileged-operation grants. No votes or generated text create approval.

## Internal decision

Use the shared types, bounds, failure ordering and ownership rules in the [crate design](../../DESIGN.md). The proposed module interface is

`pub(crate) trait ApprovalDecision { fn validate(&self, candidate: Key, approved: Key, effect: Key, granted: Key, now_ms: u64, expires_ms: u64) -> core::result::Result<Key, Fault>; }`

Match immutable candidate and exact effect, require the separate privileged grants and authenticated reviewer at the current epoch. Expiry is exclusive UTC epoch milliseconds. Any mismatch or expiry yields Stale.

## Acceptance

**ZIP-EVOLUTION-APPROVAL-T01.** Stale candidate approval rejected.

Approve C then present D. Expect Stale. At exact expiry even C yields Stale.

Isolated predicate example for this fixture

```rust
#[test]
fn approval_case() {
    let grant = |key: u8, now: u64| key == 1 && now < 10;
    assert!(!grant(2, 0) && !grant(1, 10));
}
```
