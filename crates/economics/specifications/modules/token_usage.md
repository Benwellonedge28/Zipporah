# Token usage attribution

**ZIP-ECONOMICS-TOKEN-USAGE-001 · v1.0 · Owner:** Economics maintainers. **Maturity:** D4 candidate for the local decision below. Integration and independent review remain open.

**Planned source:** `crates/economics/src/token_usage.rs`

## Required implementation behavior

Bind requested and observed input/output to model, tokenizer, provider and attempt. Preserve source and count uncertainty without conflating units.

## Local decision v1

Join by attempt, model and tokenizer before taking input and output counts. Carry the two typed pairs separately so a late estimate cannot replace a provider measurement.

Apply the [component boundary and evidence rules](../../DESIGN.md#local-decision-boundary) before invoking `tokens`. This example defines the internal decision signature, branch order and expected values. It uses synthetic inputs and cannot establish live service behavior.

```rust
pub(crate) fn tokens(
    estimate: (u64, u64),
    actual: Option<(u64, u64)>,
) -> ((u64, u64), Option<(u64, u64)>) {
    (estimate, actual)
}
#[test]
fn example() {
    assert_eq!(tokens((1, 2), Some((3, 4))), ((1, 2), Some((3, 4))));
    assert_eq!(tokens((1, 2), None), ((1, 2), None));
}
```

## Acceptance

**ZIP-ECONOMICS-TOKEN-USAGE-T01.** Estimated tokens do not overwrite confirmed provider measure.
