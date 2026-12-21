# Bounded authorized retrieval

**ZIP-RESEARCH-RETRIEVAL-001 · v1.0 · Owner:** Research maintainers. **Maturity:** D4 candidate for the internal decision. Integration and independent review remain open.

**Planned source:** `crates/research/src/retrieval.rs`

## Required implementation behavior

Validate destination and every redirect, enforce bytes and excerpt limits, preserve response digest and retrieval status.

## Internal decision

Use the shared types, bounds, failure ordering and ownership rules in the [crate design](../../DESIGN.md). The proposed module interface is

`pub(crate) trait RetrievalDecision { fn follow(&self, target: Key, offline: bool, permitted: bool, hops_left: u64, received_bytes: u64) -> core::result::Result<u64, Fault>; }`

Before each redirect require a fresh scheme, origin and resolved-address decision for that exact target. Reject denied or offline traversal before opening the next connection. Charge cumulative decoded bytes and decrement hops with checked subtraction.

## Acceptance

**ZIP-RESEARCH-RETRIEVAL-T01.** Forbidden redirect produces no request to new host.

Allow A then deny B. Expect ScopeDenied at B and just one request at A. Zero remaining hops blocks another allowed hop with Limit.

Isolated predicate example for this fixture

```rust
#[test]
fn retrieval_case() {
    let requests = ["A", "B"]
        .into_iter()
        .take_while(|h| *h == "A")
        .collect::<Vec<_>>();
    assert_eq!(requests, ["A"]);
}
```
