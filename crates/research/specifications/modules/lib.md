# Scoped research facade

**ZIP-RESEARCH-LIB-001 · v1.0 · Owner:** Research maintainers. **Maturity:** D4 candidate for the internal decision. Integration and independent review remain open.

**Planned source:** `crates/research/src/lib.rs`

## Required implementation behavior

Expose question, plan, source and evidence ports. Work stays offline by default and import starts no searches.

## Internal decision

Use the shared types, bounds, failure ordering and ownership rules in the [crate design](../../DESIGN.md). The proposed module interface is

`pub(crate) trait LibDecision { fn library(&self, index: Key, online: bool) -> core::result::Result<Key, Fault>; }`

Resolve a versioned local index handle. Keep remote capability absent unless explicitly negotiated. Defer all reads to offline_library.

## Acceptance

**ZIP-RESEARCH-LIB-T01.** Local library queries work with network clients disabled.

Open index I offline with no adapters. Resolve I, count zero DNS calls, then read a known entry through the local port.

Isolated predicate example for this fixture

```rust
#[test]
fn lib_case() {
    let clients = [("local", false)];
    assert!(!clients.iter().any(|c| c.1));
}
```
