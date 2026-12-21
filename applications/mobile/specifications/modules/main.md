# Mobile client composition

**ZIP-MOBILE-MAIN-001 · v1.0 · Owner:** Mobile maintainers. **Maturity:** D4 candidate for the local decision below. Integration and independent review remain open.

**Planned source:** `applications/mobile/src/main.rs`

## Required implementation behavior

Wire pairing, gateway, credential-reference store and redacted projection with remote review as default. Offline uses cached status only. Approvals require live authenticated scope against current expected digest.

## Local decision v1

Return visibility, stale marker and approval eligibility for an already paired authorized view. Clear the cache immediately when visibility is false. Approval still requires live gateway verification.

Apply the [component boundary and evidence rules](../../DESIGN.md#local-decision-boundary) before invoking `view`. This example defines the internal decision signature, branch order and expected values. It uses synthetic inputs and cannot establish live service behavior.

```rust
pub(crate) fn view(revoked: bool, online: bool, digest_matches: bool) -> (bool, bool, bool) {
    (
        !revoked,
        !revoked && !online,
        !revoked && online && digest_matches,
    )
}
#[test]
fn example() {
    assert_eq!(view(false, false, true), (true, true, false));
    assert_eq!(view(true, false, true), (false, false, false));
    assert_eq!(view(false, true, false), (true, false, false));
}
```

## Acceptance

**ZIP-MOBILE-MAIN-T01.** Offline approval is blocked; cached view is marked stale and cleared after revoked access.
