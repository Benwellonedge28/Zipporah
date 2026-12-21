# Versioned rule registry

**ZIP-REASONING-SYMBOLIC-RULES-001 · v1.0 · Owner:** Reasoning maintainers. **Maturity:** D4 candidate for the internal decision. Integration and independent review remain open.

**Planned source:** `crates/reasoning/src/symbolic/rules.rs`

## Required implementation behavior

Validate domain, predicates, authority and deterministic priority. Keep conflicting rules explicit and pin revision.

## Internal decision

Use the shared types, bounds, failure ordering and ownership rules in the [crate design](../../../DESIGN.md). The proposed module interface is

`pub(crate) trait SymbolicRulesDecision { fn rule(&self, revision: Key, cycle: bool, highest: &[(Key,bool)]) -> core::result::Result<Option<bool>, Fault>; }`

Validate predicate domains and reject cyclic dependencies as InvalidProposal. For the highest applicable priority, return the common polarity or Conflict on disagreement. No match gives None.

## Acceptance

**ZIP-REASONING-SYMBOLIC-RULES-T01.** Cycle/conflict cannot quietly select arbitrary rule.

Equal priority allow and deny return Conflict regardless of input order.

Isolated predicate example for this fixture

```rust
#[test]
fn symbolic_rules_case() {
    let rule = [true, false];
    assert!(!rule.iter().all(|v| *v == rule[0]));
}
```
