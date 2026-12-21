# Constraint evaluation

**ZIP-REASONING-CONSTRAINTS-001 · v1.0 · Owner:** Reasoning maintainers. **Maturity:** D4 candidate for the internal decision. Integration and independent review remain open.

**Planned source:** `crates/reasoning/src/constraints.rs`

## Required implementation behavior

Apply typed hard/soft constraints, detect incompatible obligations and preserve source authority. Unknown mandatory constraint blocks conclusion.

## Internal decision

Use the shared types, bounds, failure ordering and ownership rules in the [crate design](../../DESIGN.md). The proposed module interface is

`pub(crate) trait ConstraintsDecision { fn check(&self, required: u64, known: u64, satisfied: u64, score: i64) -> core::result::Result<bool, Fault>; }`

Use the reviewed constraint bitmap. Missing required bits in known yield MissingEvidence. Otherwise require every hard bit satisfied. Reserve soft score for ranking eligible candidates.

## Acceptance

**ZIP-REASONING-CONSTRAINTS-T01.** A score cannot override a hard denied requirement.

Known 3, required 3 and satisfied 1 with the maximum score return false.

Isolated predicate example for this fixture

```rust
#[test]
fn constraints_case() {
    let hard = |known: u64, sat: u64| known & 3 == 3 && sat & 3 == 3;
    assert!(!hard(3, 1));
}
```
