# Cost option evaluation

**ZIP-ECONOMICS-OPTIMIZATION-001 · v1.0 · Owner:** Economics maintainers. **Maturity:** D4 candidate for the local decision below. Integration and independent review remain open.

**Planned source:** `crates/economics/src/optimization.rs`

## Required implementation behavior

Rank only approved compatible options with known budgets and quality criteria. Suggest alternatives without calling provider.

## Local decision v1

Each tuple contains the current permission and quality verdict, a comparable price and a stable option ID. Filter before selecting the lowest price then lowest ID. Return an advisory choice without contacting providers.

Apply the [component boundary and evidence rules](../../DESIGN.md#local-decision-boundary) before invoking `select`. This example defines the internal decision signature, branch order and expected values. It uses synthetic inputs and cannot establish live service behavior.

```rust
pub(crate) fn select(options: &[(bool, u64, u64)], cap: u64) -> Option<u64> {
    options
        .iter()
        .filter(|&&(ok, price, _)| ok && price <= cap && cap != 0)
        .map(|&(_, price, id)| (price, id))
        .min()
        .map(|(_, id)| id)
}
#[test]
fn example() {
    assert_eq!(select(&[(false, 1, 4), (true, 5, 2)], 8), Some(2));
    assert_eq!(select(&[(true, 3, 4)], 2), None);
}
```

## Acceptance

**ZIP-ECONOMICS-OPTIMIZATION-T01.** Cheap but disallowed remote option cannot be selected.
