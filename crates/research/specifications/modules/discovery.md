# Scoped candidate discovery

**ZIP-RESEARCH-DISCOVERY-001 · v1.0 · Owner:** Research maintainers. **Maturity:** D4 candidate for the internal decision. Integration and independent review remain open.

**Planned source:** `crates/research/src/discovery.rs`

## Required implementation behavior

Enumerate approved sources using finite limits and explicit egress rules, recording candidates without claiming retrieval.

## Internal decision

Use the shared types, bounds, failure ordering and ownership rules in the [crate design](../../DESIGN.md). The proposed module interface is

`pub(crate) trait DiscoveryDecision { fn discover(&self, adapter: Key, candidates: &[(Key,u64)], max_hits: u64) -> core::result::Result<Option<Key>, Fault>; }`

Validate the adapter before enumeration. Visit the bounded rank prefix, choose the smallest rank then source key and return its locator or None for an empty prefix. Never attach an observed status.

## Acceptance

**ZIP-RESEARCH-DISCOVERY-T01.** Search snippet alone cannot become directly verified evidence.

For one snippet (S,1) return Some(S) and no source bytes. Citation still requires retrieval.

Isolated predicate example for this fixture

```rust
#[test]
fn discovery_case() {
    let hits = [("S", 1)];
    assert_eq!(hits.iter().min_by_key(|(s, r)| (*r, s)), Some(&("S", 1)));
}
```
