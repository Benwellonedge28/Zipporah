# Intelligence service boundary

**ZIP-INTELLIGENCE-LIB-001 · v1.0 · Owner:** Intelligence maintainers. **Maturity:** D4 candidate for the internal decision. Integration and independent review remain open.

**Planned source:** `crates/intelligence/src/lib.rs`

## Required implementation behavior

Expose request/response, routing, accounting and provider abstractions; no implicit adapter startup or network.

## Internal decision

Use the shared types, bounds, failure ordering and ownership rules in the [crate design](../../DESIGN.md). The proposed module interface is

`pub(crate) trait LibDecision { fn bind(&self, registry: Key, preferred: Option<Key>) -> core::result::Result<Key, Fault>; }`

Pin the namespaced adapter registry and optional preference as metadata. Return its revision and defer route resolution to generation.

## Acceptance

**ZIP-INTELLIGENCE-LIB-T01.** Creating a local interface without a provider has no external effects.

Bind an empty local registry with no preference. Return the registry revision with no startup or network calls.

Isolated predicate example for this fixture

```rust
#[test]
fn lib_case() {
    let registry: Vec<u8> = vec![];
    assert!(registry.first().is_none());
}
```
