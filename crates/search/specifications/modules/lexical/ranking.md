# Qualified lexical ranking

**ZIP-SEARCH-LEXICAL-RANKING-001 · v1.0 · Owner:** Search maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/search/src/lexical/ranking.rs`

## Required implementation behavior

Compute reviewed formula over authorized corpus only, enforce configured limit and resolve ties by stable source ID.

## Decision contract

Implement `fn rank(&mut self, postings: &[Posting], limit: u64) -> Result<Vec<Hit>, Fault>;` on this module's Decision trait. Import the [shared types and lifecycle](../../../DESIGN.md) from `crate::decision`. The shared admission, failure order, ownership and recovery rules apply.

For the proposed count profile sum distinct eligible term positions per source over unique query terms using checked integers. Sort descending then source key and first offset ascending. Cap after filtering.

## Acceptance

**ZIP-SEARCH-LEXICAL-RANKING-T01.** Private corpus terms cannot change visible rankings.

Give A and B two matches each and hidden C ten. Limit 1 yields A at 2 with or without C.

This isolated example checks one local rule. Run the complete case above against the integrated adapter before claiming acceptance.

```rust
#[test]
fn check_rank() {
    let mut v = [("B", 2, true), ("C", 10, false), ("A", 2, true)]
        .into_iter()
        .filter(|x| x.2)
        .collect::<Vec<_>>();
    v.sort_by_key(|x| (-x.1, x.0));
    assert_eq!(v[0].0, "A");
}
```
