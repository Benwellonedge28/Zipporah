# Reasoning provenance and claim linkage

**ZIP-REASONING-EVIDENCE-001 · v1.0 · Owner:** Reasoning maintainers. **Maturity:** D4 candidate for the internal decision. Integration and independent review remain open.

**Planned source:** `crates/reasoning/src/evidence.rs`

## Required implementation behavior

Pin claim, evidence reference, source revision and confidence/type. Validate references independently and preserve unknowns.

## Internal decision

Use the shared types, bounds, failure ordering and ownership rules in the [crate design](../../DESIGN.md). The proposed module interface is

`pub(crate) trait EvidenceDecision { fn resolve(&self, claim: Key, cited: Key, registry: &[(Key,Key,Key)]) -> core::result::Result<Key, Fault>; }`

Match the claim and citation to exactly one authorized inspected revision in the evidence registry. Missing match yields MissingEvidence. Divergent revisions yield Conflict.

## Acceptance

**ZIP-REASONING-EVIDENCE-T01.** A claim with missing evidence cannot pass acceptance.

Cite Z for A with only (A,X,R) observed. Expect MissingEvidence. Citing X returns R.

Isolated predicate example for this fixture

```rust
#[test]
fn evidence_case() {
    let registry = [("A", "X", "R")];
    assert_eq!(registry.iter().find(|p| p.0 == "A" && p.1 == "Z"), None);
}
```
