# Stable candidate scoring

**ZIP-CONTEXT-RELEVANCE-001 · v1.0 · Owner:** Context maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/context/src/relevance.rs`

## Required implementation behavior

Score only authorized candidates with pinned query and scorer/version, then sort by score and stable identity. Record omitted counters without unsafe text.

## Decision contract

Implement `fn score(&mut self, query: Key, scorer: Key, eligible: &[Item]) -> Result<Vec<Rank>, Fault>;` on this module's Decision trait. Import the [shared types and lifecycle](../../DESIGN.md) from `crate::decision`. The shared admission, failure order, ownership and recovery rules apply.

Require the pinned scorer and authorized input only. Compare fixed-point scores descending, then digest and source ascending. Never normalize over inaccessible candidates.

## Acceptance

**ZIP-CONTEXT-RELEVANCE-T01.** Private document similarity cannot influence visible results.

Score permitted A at 7 with and without a private candidate scored 99 upstream. Require the same sole rank A at 7.

This isolated example checks one local rule. Run the complete case above against the integrated adapter before claiming acceptance.

```rust
#[test]
fn check_score() {
    let top = [(7, true), (99, false)].into_iter().filter(|x| x.1).max();
    assert_eq!(top, Some((7, true)));
}
```
