# Typed scoped routes

**ZIP-STUDIO-NAVIGATION-001 · v1.0 · Owner:** Studio maintainers. **Maturity:** D4 candidate for the local decision below. Integration and independent review remain open.

**Planned source:** `applications/studio/src/navigation.rs`

## Required implementation behavior

Represent route with workspace and optional typed identity. Validate target scope before opening view and distinguish missing from stale projection. Persist only user navigation preference.

## Local decision v1

Resolve opaque document IDs through the active workspace projection. Deny foreign targets before lookup, return missing for unknown IDs and refresh stale routes.

Apply the [component boundary and evidence rules](../../DESIGN.md#local-decision-boundary) before invoking `open`. This example defines the internal decision signature, branch order and expected values. It uses synthetic inputs and cannot establish live service behavior.

```rust
pub(crate) fn open(active: u64, route: u64, known: bool, fresh: bool) -> bool {
    active == route && known && fresh
}
#[test]
fn example() {
    assert_eq!(open(3, 3, true, true), true);
    assert_eq!(open(3, 4, true, true), false);
}
```

## Acceptance

**ZIP-STUDIO-NAVIGATION-T01.** A route cannot open another workspace through untrusted document content.
