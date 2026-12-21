# Authorized ranked retrieval

**ZIP-MEMORY-RETRIEVAL-001 · v1.0 · Owner:** Memory maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/memory/src/retrieval.rs`

## Required implementation behavior

Filter scope and expiry before scoring, bound results and expose generation cursor. Do not use hidden results to adjust visible scoring.

## Decision contract

Implement `fn search(&mut self, scope: &Scope, query: &Query, records: &[Record]) -> Result<Page, Fault>;` on this module's Decision trait. Import the [shared types and lifecycle](../../DESIGN.md) from `crate::decision`. The shared admission, failure order, ownership and recovery rules apply.

Bind cursor to generation and actor. Select only matching unexpired records above the deletion fence. Score the visible subset, then order by descending score and ascending key.

## Acceptance

**ZIP-MEMORY-RETRIEVAL-T01.** Expired or cross-tenant record does not alter visible ranking.

Use visible A at 5, expired B at 8 and private C at 9. Limit 1 must return A with no hidden continuation.

This isolated example checks one local rule. Run the complete case above against the integrated adapter before claiming acceptance.

```rust
#[test]
fn check_search() {
    let top = [(5, "A", 99), (8, "A", 10), (9, "B", 99)]
        .into_iter()
        .filter(|r| r.1 == "A" && r.2 > 10)
        .map(|r| r.0)
        .max();
    assert_eq!(top, Some(5));
}
```
