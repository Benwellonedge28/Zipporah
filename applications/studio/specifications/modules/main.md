# Native Studio composition

**ZIP-STUDIO-MAIN-001 · v1.0 · Owner:** Studio maintainers. **Maturity:** D4 candidate for the local decision below. Integration and independent review remain open.

**Planned source:** `applications/studio/src/main.rs`

## Required implementation behavior

Wire application state and authorized local gateway adapter; keep input, data and metrics scoped to active workspace. No direct repository mutation from top-level UI.

## Local decision v1

Wire read-only local views before connecting a remote adapter. Disable remote controls on any unavailable input. Startup creates no mutation request.

Apply the [component boundary and evidence rules](../../DESIGN.md#local-decision-boundary) before invoking `remote`. This example defines the internal decision signature, branch order and expected values. It uses synthetic inputs and cannot establish live service behavior.

```rust
pub(crate) fn remote(connected: bool, enabled: bool, scoped: bool) -> bool {
    connected && enabled && scoped
}
#[test]
fn example() {
    assert_eq!(remote(true, true, true), true);
    assert_eq!(remote(false, true, true), false);
}
```

## Acceptance

**ZIP-STUDIO-MAIN-T01.** Start offline with disabled remote features and no implicit effect.
