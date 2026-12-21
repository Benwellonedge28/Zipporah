# Published maintenance evidence

**ZIP-MAINTENANCE-REPORTING-001 · v1.0 · Owner:** Maintenance maintainers. **Maturity:** D4 candidate for the local decision below. Integration and independent review remain open.

**Planned source:** `crates/maintenance/src/reporting.rs`

## Required implementation behavior

Summarize actual observations, approved/blocked proposals, verified backups and unknown effects; omit sensitive payloads.

## Local decision v1

Join each required check once by manifest key. Preserve absence, rejection and positive evidence independently. Render a separate pending section for unknown effects.

Apply the [component boundary and evidence rules](../../DESIGN.md#local-decision-boundary) before invoking `verified`. This example defines the internal decision signature, branch order and expected values. It uses synthetic inputs and cannot establish live service behavior.

```rust
pub(crate) fn verified(required: usize, results: &[Option<bool>]) -> bool {
    required != 0 && required == results.len() && results.iter().all(|v| *v == Some(true))
}
#[test]
fn example() {
    assert_eq!(verified(2, &[Some(true), None]), false);
    assert_eq!(verified(2, &[Some(true)]), false);
    assert_eq!(verified(1, &[Some(true)]), true);
}
```

## Acceptance

**ZIP-MAINTENANCE-REPORTING-T01.** No unexecuted check described as verified.
