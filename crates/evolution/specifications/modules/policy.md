# Non-self-amending boundary

**ZIP-EVOLUTION-POLICY-001 · v1.0 · Owner:** Evolution maintainers. **Maturity:** D4 candidate for the internal decision. Integration and independent review remain open.

**Planned source:** `crates/evolution/src/policy.rs`

## Required implementation behavior

Apply higher policy to experiment and learning data; require separate owner approval for security, governance and verification changes.

## Internal decision

Use the shared types, bounds, failure ordering and ownership rules in the [crate design](../../DESIGN.md). The proposed module interface is

`pub(crate) trait PolicyDecision { fn permit(&self, author: Key, approver: Option<Key>, privileged: bool, wider: bool, consent: bool) -> core::result::Result<bool, Fault>; }`

Reject self-expansion or unconsented data access. For changes touching authorization, governance, security or verification require distinct authenticated owner approval scoped to this exact change. A missing approval returns false.

## Acceptance

**ZIP-EVOLUTION-POLICY-T01.** Agent cannot widen own edit or deployment authority.

Proposer A names A as reviewer for a privileged change. Return false. Self-expansion yields GovernanceChangeDenied.

Isolated predicate example for this fixture

```rust
#[test]
fn policy_case() {
    let admit = |actor: u8, reviewer: Option<u8>, wider: bool| {
        !wider && reviewer.is_some_and(|r| r != actor)
    };
    assert!(!admit(1, Some(1), false) && !admit(1, Some(2), true));
}
```
