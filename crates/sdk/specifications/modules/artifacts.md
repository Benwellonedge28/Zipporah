# Bounded artifact client

**ZIP-SDK-ARTIFACTS-001 · v1.0 · Owner:** Sdk maintainers. **Maturity:** D4 candidate for the local decision below. Integration and independent review remain open.

**Planned source:** `crates/sdk/src/artifacts.rs`

## Required implementation behavior

Verify exact ref/digest/scope, stream finite bytes and distinguish partial read, rechecking current policy before transfer.

## Local decision v1

Stream into bounded private staging. Compare the final verified digest only after declared length and terminal marker match. Discard failed bytes before publication.

Apply the [component boundary and evidence rules](../../DESIGN.md#local-decision-boundary) before invoking `complete`. This example defines the internal decision signature, branch order and expected values. It uses synthetic inputs and cannot establish live service behavior.

```rust
pub(crate) fn complete(expected: [u8; 32], observed: [u8; 32], eof: bool) -> bool {
    eof && expected == observed
}
#[test]
fn example() {
    assert_eq!(complete([1; 32], [1; 32], true), true);
    assert_eq!(complete([1; 32], [2; 32], true), false);
}
```

## Acceptance

**ZIP-SDK-ARTIFACTS-T01.** Invalid digest never returns completed artifact.
