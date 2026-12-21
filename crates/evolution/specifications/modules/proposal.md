# Immutable improvement proposal

**ZIP-EVOLUTION-PROPOSAL-001 · v1.0 · Owner:** Evolution maintainers. **Maturity:** D4 candidate for the internal decision. Integration and independent review remain open.

**Planned source:** `crates/evolution/src/proposal.rs`

## Required implementation behavior

Bind problem, candidate changes, intended effect, evidence plan and reviewed scope. Self-authorship grants no authority to activate.

## Internal decision

Use the shared types, bounds, failure ordering and ownership rules in the [crate design](../../DESIGN.md). The proposed module interface is

`pub(crate) trait ProposalDecision { fn submit(&self, diff: Key, scope: Key, evidence_plan: Key, self_grant: bool) -> core::result::Result<Key, Fault>; }`

Validate the problem, intended effect and evidence bindings against the authorized diff scope. Reject any attempt to include self-approval as GovernanceChangeDenied. Return the diff pin for evaluation only.

## Acceptance

**ZIP-EVOLUTION-PROPOSAL-T01.** A proposal to change governance cannot authorize itself.

Submit a governance change granting the proposer approval rights. Expect GovernanceChangeDenied and no activation.

Isolated predicate example for this fixture

```rust
#[test]
fn proposal_case() {
    let allowed = |self_grant: bool| !self_grant;
    assert!(!allowed(true));
}
```
