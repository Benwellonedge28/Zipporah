# Immutable candidate snapshot

**ZIP-EVOLUTION-CANDIDATE-001 · v1.0 · Owner:** Evolution maintainers. **Maturity:** D4 candidate for the internal decision. Integration and independent review remain open.

**Planned source:** `crates/evolution/src/candidate.rs`

## Required implementation behavior

Pin patch, source tree, diff scope and required artifacts, separating generated candidate from approved activation target.

## Internal decision

Use the shared types, bounds, failure ordering and ownership rules in the [crate design](../../DESIGN.md). The proposed module interface is

`pub(crate) trait CandidateDecision { fn pin(&self, tree: Key, patch: Key, scope: Key, artifacts: Key, evaluated: [Key;4]) -> core::result::Result<Key, Fault>; }`

Compare tree, diff, authorized scope and artifact set in that order against the evaluation record. Any drift invalidates the evidence as Stale. Return the pinned tree only.

## Acceptance

**ZIP-EVOLUTION-CANDIDATE-T01.** Altered diff invalidates previously collected evidence.

Replace patch D with E. Expect Stale even with unchanged artifact names.

Isolated predicate example for this fixture

```rust
#[test]
fn candidate_case() {
    let mut pin = [1; 4];
    let old = pin;
    pin[1] = 2;
    assert_ne!(pin, old);
}
```
