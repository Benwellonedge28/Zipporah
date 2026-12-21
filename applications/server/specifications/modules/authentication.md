# Session, audience and revocation

**ZIP-SERVER-AUTHENTICATION-001 · v1.0 · Owner:** Server maintainers. **Maturity:** D4 candidate for the local decision below. Integration and independent review remain open.

**Planned source:** `applications/server/src/authentication.rs`

## Required implementation behavior

Verify authenticated session, target audience, workspace and live revocation epoch before accessing route resources. Distinguish identity failure from scope denial without disclosing private existence.

## Local decision v1

After authenticating the session, reject revocation, audience mismatch or epoch drift before protected lookup. Check workspace scope separately after identity succeeds.

Apply the [component boundary and evidence rules](../../DESIGN.md#local-decision-boundary) before invoking `authorize`. This example defines the internal decision signature, branch order and expected values. It uses synthetic inputs and cannot establish live service behavior.

```rust
pub(crate) fn authorize(audience: u64, target: u64, epoch: u64, live: u64, revoked: bool) -> bool {
    !revoked && audience == target && epoch == live
}
#[test]
fn example() {
    assert_eq!(authorize(1, 1, 3, 3, false), true);
    assert_eq!(authorize(1, 2, 3, 3, false), false);
}
```

## Acceptance

**ZIP-SERVER-AUTHENTICATION-T01.** Wrong audience, revoked session and stale epoch cannot enter handlers.
