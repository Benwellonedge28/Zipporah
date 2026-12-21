# Bounded graph walk

**ZIP-KNOWLEDGE-TRAVERSAL-001 · v1.0 · Owner:** Knowledge maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/knowledge/src/traversal.rs`

## Required implementation behavior

Visit stable eligible edge order, enforce visited/depth/result/resource limits before expansion and report explicit truncation.

## Decision contract

Implement `fn walk(&mut self, snapshot: &Snapshot, root: Key, depth: u64, limit: u64) -> Result<Page, Fault>;` on this module's Decision trait. Import the [shared types and lifecycle](../../DESIGN.md) from `crate::decision`. The shared admission, failure order, ownership and recovery rules apply.

Use breadth-first traversal from depth zero. Filter before enqueue, order eligible neighbors by key and mark visited on enqueue. Return descendants only. Stop at the effective depth, work or result bound with explicit partial status.

## Acceptance

**ZIP-KNOWLEDGE-TRAVERSAL-T01.** Cycle terminates and configured lower depth changes output without rebuild.

Walk A to B to C to A. Depth 1 yields B and a cutoff. Depth 3 yields B,C exactly once. Hide B and expect no descendants.

This isolated example checks one local rule. Run the complete case above against the integrated adapter before claiming acceptance.

```rust
#[test]
fn check_walk() {
    let walk = |depth: usize, b: bool| {
        let mut seen = vec![0];
        for n in [1, 2, 0].into_iter().take(depth) {
            if !b || seen.contains(&n) {
                break;
            }
            seen.push(n)
        }
        seen[1..].to_vec()
    };
    assert_eq!(walk(1, true), [1]);
    assert_eq!(walk(3, true), [1, 2]);
    assert!(walk(3, false).is_empty());
}
```
