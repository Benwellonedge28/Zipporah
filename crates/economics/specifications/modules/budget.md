# Atomic budget reservation

**ZIP-ECONOMICS-BUDGET-001 · v1.0 · Owner:** Economics maintainers. **Maturity:** D4 candidate for the local decision below. Integration and independent review remain open.

**Planned source:** `crates/economics/src/budget.rs`

## Required implementation behavior

Reserve finite approved amount in exact workspace/period/unit before dispatch and atomically prevent overspend. Zero amount disables paid actions.

## Local decision v1

This exclusive debit is one bucket within the transaction. Execute against scratch values first and publish every affected bucket together. The fixture uses a mutex to model serialization of two requests for seven minor units against a remaining ten.

Apply the [component boundary and evidence rules](../../DESIGN.md#local-decision-boundary) before invoking `reserve`. This example defines the internal decision signature, branch order and expected values. It uses synthetic inputs and cannot establish live service behavior.

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reject {
    BudgetExceeded,
}
use Reject::*;

pub(crate) fn reserve(remaining: &mut u64, minor: u64) -> Result<(), Reject> {
    if *remaining == 0 || minor == 0 || minor > *remaining {
        return Err(BudgetExceeded);
    }
    *remaining -= minor;
    Ok(())
}
#[test]
fn example() {
    let balance = std::sync::Mutex::new(10);
    let accepted = std::thread::scope(|s| {
        let try_one = || reserve(&mut balance.lock().unwrap(), 7).is_ok();
        let a = s.spawn(try_one);
        let b = s.spawn(try_one);
        [a.join().unwrap(), b.join().unwrap()]
    });
    assert_eq!(accepted.iter().filter(|&&x| x).count(), 1);
    assert_eq!(*balance.lock().unwrap(), 3);
    assert_eq!(reserve(&mut 0, 1), Err(BudgetExceeded));
}
```

## Acceptance

**ZIP-ECONOMICS-BUDGET-T01.** Concurrent calls cannot reserve same remaining funds.
