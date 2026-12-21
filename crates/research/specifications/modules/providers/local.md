# Scoped local artifact adapter

**ZIP-RESEARCH-PROVIDERS-LOCAL-001 · v1.0 · Owner:** Research maintainers. **Maturity:** D4 candidate for the internal decision. Integration and independent review remain open.

**Planned source:** `crates/research/src/providers/local.rs`

## Required implementation behavior

Read approved rooted files under finite bounds; hash and record provenance. No external fetch on missing data.

## Internal decision

Use the shared types, bounds, failure ordering and ownership rules in the [crate design](../../../DESIGN.md). The proposed module interface is

`pub(crate) trait ProvidersLocalDecision { fn readable(&self, root: Key, artifact: Key, confined: bool, approved: bool, size: u64) -> core::result::Result<Key, Fault>; }`

Require the security adapter to attest confinement of the already resolved handle under the root with no link escape. Check authorization and size before reading. Return the artifact key for a bounded digesting read.

## Acceptance

**ZIP-RESEARCH-PROVIDERS-LOCAL-T01.** Unsafe path or unapproved artifact refused before reading.

An escaping link with an approved spelling yields ScopeDenied and zero reads.

Isolated predicate example for this fixture

```rust
#[test]
fn providers_local_case() {
    let read = |confined: bool, approved: bool| confined && approved;
    assert!(!read(false, true));
}
```
