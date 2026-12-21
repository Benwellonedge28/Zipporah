# Pinned evidence baseline

**ZIP-EVOLUTION-BASELINE-001 · v1.0 · Owner:** Evolution maintainers. **Maturity:** D4 candidate for the internal decision. Integration and independent review remain open.

**Planned source:** `crates/evolution/src/baseline.rs`

## Required implementation behavior

Record current candidate, toolchain, configuration, fixtures and accepted outcomes necessary for comparison.

## Internal decision

Use the shared types, bounds, failure ordering and ownership rules in the [crate design](../../DESIGN.md). The proposed module interface is

`pub(crate) trait BaselineDecision { fn reuse(&self, stored: [Key;5], current: [Key;5]) -> core::result::Result<bool, Fault>; }`

Compare the complete ordered tuple of tree, toolchain, configuration, fixtures and accepted outcomes. Invalidate the entire comparison when any key changes.

## Acceptance

**ZIP-EVOLUTION-BASELINE-T01.** Changed fixture invalidates reuse of old baseline result.

Change the fourth key only. Expect false and a new baseline run.

Isolated predicate example for this fixture

```rust
#[test]
fn baseline_case() {
    let mut key = [1; 5];
    let original = key;
    key[3] = 2;
    assert_ne!(key, original);
}
```
