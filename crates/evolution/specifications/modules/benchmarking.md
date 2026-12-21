# Comparable efficiency experiment

**ZIP-EVOLUTION-BENCHMARKING-001 · v1.0 · Owner:** Evolution maintainers. **Maturity:** D4 candidate for the internal decision. Integration and independent review remain open.

**Planned source:** `crates/evolution/src/benchmarking.rs`

## Required implementation behavior

Bind workload, profile, seeds and measured resources to exact revisions, preserve raw observed evidence and configured tolerances.

## Internal decision

Use the shared types, bounds, failure ordering and ownership rules in the [crate design](../../DESIGN.md). The proposed module interface is

`pub(crate) trait BenchmarkingDecision { fn compare(&self, reference: Key, candidate: Key, baseline_ns: u64, candidate_ns: u64) -> core::result::Result<i128, Fault>; }`

Require matching experiment manifests covering host capacity, workload, profile, seeds and resource sampling. On mismatch return Stale. Preserve raw nanoseconds and return signed baseline minus candidate in nanoseconds.

## Acceptance

**ZIP-EVOLUTION-BENCHMARKING-T01.** Different host capacity cannot be claimed as code improvement.

Different capacities yield Stale even with a faster candidate. Equal manifests with 100 and 80 ns give 20.

Isolated predicate example for this fixture

```rust
#[test]
fn benchmarking_case() {
    let delta = |same: bool| same.then_some(100i128 - 80);
    assert_eq!(delta(false), None);
    assert_eq!(delta(true), Some(20));
}
```
