# Versioned reasoning request

**ZIP-REASONING-PROBLEM-001 · v1.0 · Owner:** Reasoning maintainers. **Maturity:** D4 candidate for the internal decision. Integration and independent review remain open.

**Planned source:** `crates/reasoning/src/problem.rs`

## Required implementation behavior

Bind exact objective, constraints, approved evidence, scope and review criteria. Require bounded input and stable digest.

## Internal decision

Use the shared types, bounds, failure ordering and ownership rules in the [crate design](../../DESIGN.md). The proposed module interface is

`pub(crate) trait ProblemDecision { fn pin(&self, objective: Key, criteria: Key, constraints: Key, prior: Option<(Key,Key,Key)>) -> core::result::Result<bool, Fault>; }`

Bind objective including workspace and evidence scope, hard constraints and criteria by immutable key. Prior evidence is reusable only when the entire tuple matches and authorization is current.

## Acceptance

**ZIP-REASONING-PROBLEM-T01.** Changed question cannot inherit old conclusion evidence.

Replace objective Q with R while preserving criteria and constraints. Expect false.

Isolated predicate example for this fixture

```rust
#[test]
fn problem_case() {
    let reuse = |p: (u8, u8, u8)| p == (1, 2, 3);
    assert!(!reuse((2, 2, 3)));
}
```
