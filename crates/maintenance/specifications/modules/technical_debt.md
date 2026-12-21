# Evidence-linked maintenance findings

**ZIP-MAINTENANCE-TECHNICAL-DEBT-001 · v1.0 · Owner:** Maintenance maintainers. **Maturity:** D4 candidate for the local decision below. Integration and independent review remain open.

**Planned source:** `crates/maintenance/src/technical_debt.rs`

## Required implementation behavior

Record observed source, severity rationale, scope and candidate remediation. Findings do not authorize edits.

## Local decision v1

Keep heuristic-only observations advisory. Forward only the evidence reference and severity code to a human review queue. Attach rationale and the source revision through the evidence record. No returned value carries an edit capability.

Apply the [component boundary and evidence rules](../../DESIGN.md#local-decision-boundary) before invoking `review`. This example defines the internal decision signature, branch order and expected values. It uses synthetic inputs and cannot establish live service behavior.

```rust
pub(crate) fn review(evidence: Option<u64>, severity: u8) -> Option<(u64, u8)> {
    evidence.map(|id| (id, severity))
}
#[test]
fn example() {
    assert_eq!(review(None, 4), None);
    assert_eq!(review(Some(9), 4), Some((9, 4)));
}
```

## Acceptance

**ZIP-MAINTENANCE-TECHNICAL-DEBT-T01.** Heuristic-only signal stays advisory.
