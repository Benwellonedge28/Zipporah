# Explicit web retrieval adapter

**ZIP-RESEARCH-PROVIDERS-WEB-001 · v1.0 · Owner:** Research maintainers. **Maturity:** D4 candidate for the internal decision. Integration and independent review remain open.

**Planned source:** `crates/research/src/providers/web.rs`

## Required implementation behavior

Validate reviewed scheme, endpoint and redirects before egress, bound bytes and excerpts and mark retrieval failures honestly.

## Internal decision

Use the shared types, bounds, failure ordering and ownership rules in the [crate design](../../../DESIGN.md). The proposed module interface is

`pub(crate) trait ProvidersWebDecision { fn authorize(&self, destination: Key, offline: bool, public_only: bool, private: bool, allowed: bool) -> core::result::Result<Key, Fault>; }`

Require a current destination decision for the approved scheme, host, port and resolved addresses. Block private disclosure on public-only routes before serialization. Offline suppresses all network lookup. Reapply checks at every hop.

## Acceptance

**ZIP-RESEARCH-PROVIDERS-WEB-T01.** Private query restriction denies external transmission.

Private text on an otherwise approved public endpoint yields ScopeDenied before DNS. An offline public request yields Offline.

Isolated predicate example for this fixture

```rust
#[test]
fn providers_web_case() {
    let allow = |private: bool, public: bool, offline: bool| !offline && !(private && public);
    assert!(!allow(true, true, false) && !allow(false, true, true));
}
```
