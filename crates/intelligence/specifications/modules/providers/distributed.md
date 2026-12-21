# Distributed inference provider

**ZIP-INTELLIGENCE-PROVIDERS-DISTRIBUTED-001 · v1.0 · Owner:** Intelligence maintainers. **Maturity:** D4 candidate for the internal decision. Integration and independent review remain open.

**Planned source:** `crates/intelligence/src/providers/distributed.rs`

## Required implementation behavior

Select authenticated admitted node, bind context/epoch and resource lease, verify final output and stale state. Transfer needs explicit egress scope.

## Internal decision

Use the shared types, bounds, failure ordering and ownership rules in the [crate design](../../../DESIGN.md). The proposed module interface is

`pub(crate) trait ProvidersDistributedDecision { fn receive(&self, node: Key, epoch: u64, current: u64, bound: bool, verified: bool) -> core::result::Result<Key, Fault>; }`

Require authenticated node, transfer scope and lease binding to the exact context. Reject a stale epoch before accepting verified output. Invalid verification yields InvalidOutput.

## Acceptance

**ZIP-INTELLIGENCE-PROVIDERS-DISTRIBUTED-T01.** Old node result cannot replace current verified response.

Return a valid old result from epoch 3 after epoch 4 takes over. Expect Stale and the current result unchanged.

Isolated predicate example for this fixture

```rust
#[test]
fn providers_distributed_case() {
    let accept = |epoch: u64, verified: bool| epoch == 4 && verified;
    assert!(!accept(3, true));
}
```
