# Hybrid evidence boundary

**ZIP-REASONING-HYBRID-MOD-001 · v1.0 · Owner:** Reasoning maintainers. **Maturity:** D4 candidate for the internal decision. Integration and independent review remain open.

**Planned source:** `crates/reasoning/src/hybrid/mod.rs`

## Required implementation behavior

Combine deterministic and model-assisted outputs only under same pinned problem, separating confirmed from speculative results.

## Internal decision

Use the shared types, bounds, failure ordering and ownership rules in the [crate design](../../../DESIGN.md). The proposed module interface is

`pub(crate) trait HybridModDecision { fn merge(&self, problem: Key, suggested_for: Key, observed: Proof, proposal: Key) -> core::result::Result<Verdict, Fault>; }`

Reject problem drift as Stale. Retain checked counterexamples and uncertainty. Suggest only a proposal supported by Proved on the same problem, otherwise Abstain.

## Acceptance

**ZIP-REASONING-HYBRID-MOD-T01.** Generated suggestion cannot overwrite observed solver counterexample.

A generated suggestion with a checked counterexample returns Abstain and preserves the witness.

Isolated predicate example for this fixture

```rust
#[test]
fn hybrid_mod_case() {
    let suggest = |proof: &str| proof == "proved";
    assert!(!suggest("counterexample"));
}
```
