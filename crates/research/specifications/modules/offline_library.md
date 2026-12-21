# Local evidence catalog

**ZIP-RESEARCH-OFFLINE-LIBRARY-001 · v1.0 · Owner:** Research maintainers. **Maturity:** D4 candidate for the internal decision. Integration and independent review remain open.

**Planned source:** `crates/research/src/offline_library.rs`

## Required implementation behavior

Index approved local objects and metadata with stable cursors; check content digest and access before returning. Never refresh over network automatically.

## Internal decision

Use the shared types, bounds, failure ordering and ownership rules in the [crate design](../../DESIGN.md). The proposed module interface is

`pub(crate) trait OfflineLibraryDecision { fn lookup(&self, index: Key, cursor_revision: Key, entry: Option<Key>, matches: bool) -> core::result::Result<Key, Fault>; }`

Pin the index revision for the cursor. Reject drift as Stale before enumeration. Require an accessible local record and validate its digest against stored bytes. A miss is SourceUnavailable.

## Acceptance

**ZIP-RESEARCH-OFFLINE-LIBRARY-T01.** Missing local source reported unavailable under offline policy.

Look up a missing record on the pinned index and verify SourceUnavailable with no remote attempt.

Isolated predicate example for this fixture

```rust
#[test]
fn offline_library_case() {
    let lookup = |k: u8| [1, 2].into_iter().find(|v| *v == k);
    assert_eq!(lookup(3), None);
}
```
