# Evidence-linked counteranalysis

**ZIP-REASONING-CRITIQUE-001 · v1.0 · Owner:** Reasoning maintainers. **Maturity:** D4 candidate for the internal decision. Integration and independent review remain open.

**Planned source:** `crates/reasoning/src/critique.rs`

## Required implementation behavior

Challenge assumptions with cited facts and falsification tests; keep proposed counterexamples unverified until checked.

## Internal decision

Use the shared types, bounds, failure ordering and ownership rules in the [crate design](../../DESIGN.md). The proposed module interface is

`pub(crate) trait CritiqueDecision { fn challenge(&self, claim: Key, counter: Option<Key>, observed: bool) -> core::result::Result<Support, Fault>; }`

Require an independently fetched and scoped counterexample linked to this claim. A checked contradiction yields Refuted. A proposed falsification or unobserved citation yields Unknown.

## Acceptance

**ZIP-REASONING-CRITIQUE-T01.** Unfetched source is flagged rather than presented as counterevidence.

Provide an unfetched counterexample key and expect Unknown, with no evidence promotion.

Isolated predicate example for this fixture

```rust
#[test]
fn critique_case() {
    let refute = |k: Option<u8>, seen: bool| seen && k.is_some();
    assert!(!refute(Some(1), false));
}
```
