# Bounded solver qualification

**ZIP-REASONING-SYMBOLIC-SOLVER-001 · v1.0 · Owner:** Reasoning maintainers. **Maturity:** D4 candidate for the internal decision. Integration and independent review remain open.

**Planned source:** `crates/reasoning/src/symbolic/solver.rs`

## Required implementation behavior

Return proved, counterexample, unknown or exhausted tied to exact model and solver/version. Limit search under lease.

## Internal decision

Use the shared types, bounds, failure ordering and ownership rules in the [crate design](../../../DESIGN.md). The proposed module interface is

`pub(crate) trait SymbolicSolverDecision { fn conclude(&self, model: Key, solver: Key, exhausted: bool, complete: bool, witness: Option<Key>) -> core::result::Result<Proof, Fault>; }`

Bind the exact solver build and model to the trace. Exhaustion returns Exhausted even with a partial candidate. Otherwise a checked counterexample takes priority. Only a complete checked derivation yields Proved. All remaining outcomes are Unknown.

## Acceptance

**ZIP-REASONING-SYMBOLIC-SOLVER-T01.** Timeout never yields proof even with partial candidate.

Interrupt a partial derivation at its search bound. Expect Exhausted with no proof.

Isolated predicate example for this fixture

```rust
#[test]
fn symbolic_solver_case() {
    let prove = |timeout: bool, complete: bool| !timeout && complete;
    assert!(!prove(true, false));
}
```
