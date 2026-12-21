# Comparable provider price view

**ZIP-ECONOMICS-PROVIDER-COMPARISON-001 · v1.0 · Owner:** Economics maintainers. **Maturity:** D4 candidate for the local decision below. Integration and independent review remain open.

**Planned source:** `crates/economics/src/provider_comparison.rs`

## Required implementation behavior

Normalize quoted units and rate validity, separate estimates from actual bills, and mark unknown currency conversion or unqualified offerings.

## Local decision v1

Compare valid estimates for the same workload using currency ID, unit definition ID including tokenizer, and minor amount. Require an approved normalization schedule before comparing unequal domains.

Apply the [component boundary and evidence rules](../../DESIGN.md#local-decision-boundary) before invoking `compare`. This example defines the internal decision signature, branch order and expected values. It uses synthetic inputs and cannot establish live service behavior.

```rust
pub(crate) fn compare(a: (u32, u32, u64), b: (u32, u32, u64)) -> Option<std::cmp::Ordering> {
    if (a.0, a.1) != (b.0, b.1) {
        return None;
    }
    Some(a.2.cmp(&b.2))
}
#[test]
fn example() {
    assert_eq!(compare((1, 2, 3), (2, 2, 3)), None);
    assert_eq!(compare((1, 2, 3), (1, 3, 3)), None);
    assert_eq!(
        compare((1, 2, 3), (1, 2, 4)),
        Some(std::cmp::Ordering::Less)
    );
}
```

## Acceptance

**ZIP-ECONOMICS-PROVIDER-COMPARISON-T01.** Different tokens/currency cannot silently compare as equal.
