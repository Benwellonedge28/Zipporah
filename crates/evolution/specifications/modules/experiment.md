# Isolated admitted experiment

**ZIP-EVOLUTION-EXPERIMENT-001 · v1.0 · Owner:** Evolution maintainers. **Maturity:** D4 candidate for the internal decision. Integration and independent review remain open.

**Planned source:** `crates/evolution/src/experiment.rs`

## Required implementation behavior

Pin qualified fixture and candidate, use finite sandbox budget, record actual outcomes and preserve unresolved effects. Private data requires consent.

## Internal decision

Use the shared types, bounds, failure ordering and ownership rules in the [crate design](../../DESIGN.md). The proposed module interface is

`pub(crate) trait ExperimentDecision { fn stage(&self, candidate: Key, fixture: Key, isolated: bool, consent: bool, provider_allowed: bool) -> core::result::Result<Key, Fault>; }`

Require isolated worktree and qualified fixtures before any execution. Require permission for every data use and requested destination. Missing confinement yields Unsupported. Return the sandbox candidate reference.

## Acceptance

**ZIP-EVOLUTION-EXPERIMENT-T01.** Experiment cannot contact unapproved provider or promote its own result.

Request an unapproved provider in an otherwise admitted sandbox. Expect ScopeDenied before contact and no promotion.

Isolated predicate example for this fixture

```rust
#[test]
fn experiment_case() {
    let run = |sandbox: bool, provider: bool| sandbox && provider;
    assert!(!run(true, false));
}
```
