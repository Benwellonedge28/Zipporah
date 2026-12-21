# Governed proposal generation

**ZIP-REASONING-HYBRID-MODEL-ASSISTED-001 · v1.0 · Owner:** Reasoning maintainers. **Maturity:** D4 candidate for the internal decision. Integration and independent review remain open.

**Planned source:** `crates/reasoning/src/hybrid/model_assisted.rs`

## Required implementation behavior

Use authorized context and route, validate proposed structure and match every claim to traceable evidence before promotion.

## Internal decision

Use the shared types, bounds, failure ordering and ownership rules in the [crate design](../../../DESIGN.md). The proposed module interface is

`pub(crate) trait HybridModelAssistedDecision { fn review(&self, context: Key, route: Key, valid: bool, citations: &[Key], observed: &[Key]) -> core::result::Result<Verdict, Fault>; }`

Require the authorized context and route and validate proposal structure first. Invalid shape yields InvalidProposal. Abstain on missing or unresolved citation. Complete linkage permits a suggestion keyed to the context for further review only.

## Acceptance

**ZIP-REASONING-HYBRID-MODEL-ASSISTED-T01.** Hallucinated citation remains unverified.

A generated citation Z with observed X yields Abstain. No acceptance receipt is created.

Isolated predicate example for this fixture

```rust
#[test]
fn hybrid_model_assisted_case() {
    let cited = ["Z"];
    assert!(!cited.iter().all(|k| ["X"].contains(k)));
}
```
