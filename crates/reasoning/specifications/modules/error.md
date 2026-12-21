# Reasoning failure vocabulary

**ZIP-REASONING-ERROR-001 · v1.0 · Owner:** Reasoning maintainers. **Maturity:** D4 candidate for the internal decision. Integration and independent review remain open.

**Planned source:** `crates/reasoning/src/error.rs`

## Required implementation behavior

Classify invalid problem, unsatisfied constraint, budget, contradictory evidence, no qualified method and unresolved conclusion.

## Internal decision

Use the shared types, bounds, failure ordering and ownership rules in the [crate design](../../DESIGN.md). The proposed module interface is

`pub(crate) trait ErrorDecision { fn failure(&self, invalid: bool, denied: bool, evidence: bool, conflict: bool) -> core::result::Result<Option<Fault>, Fault>; }`

Resolve denial before invalid proposal, then conflict before missing evidence. A clean result still requires evaluation.

## Acceptance

**ZIP-REASONING-ERROR-T01.** Missing evidence never becomes successful proof.

With no evidence and no conflict expect Some(MissingEvidence) and no proof.

Isolated predicate example for this fixture

```rust
#[test]
fn error_case() {
    let proof = |seen: bool, conflict: bool| seen && !conflict;
    assert!(!proof(false, false));
}
```
