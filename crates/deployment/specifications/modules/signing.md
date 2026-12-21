# Scoped release signature

**ZIP-DEPLOYMENT-SIGNING-001 · v1.0 · Owner:** Deployment maintainers. **Maturity:** D4 candidate for the local decision below. Integration and independent review remain open.

**Planned source:** `crates/deployment/src/signing.rs`

## Required implementation behavior

Request signing through qualified key adapter only after verifying artifact and authorization. Bind domain, release manifest and version.

## Local decision v1

Use the adapter registry to bind the release domain, manifest version and dedicated key purpose before sending the verified manifest digest to the signer. Do not load key material into deployment records.

Apply the [component boundary and evidence rules](../../DESIGN.md#local-decision-boundary) before invoking `purpose`. This example defines the internal decision signature, branch order and expected values. It uses synthetic inputs and cannot establish live service behavior.

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reject {
    WrongPurpose,
}
use Reject::*;

pub(crate) fn purpose(domain: &str, version: u16, release_key: bool) -> Result<(), Reject> {
    if domain != "release" || version != 1 || !release_key {
        Err(WrongPurpose)
    } else {
        Ok(())
    }
}
#[test]
fn example() {
    assert_eq!(purpose("build", 1, true), Err(WrongPurpose));
    assert_eq!(purpose("release", 1, false), Err(WrongPurpose));
    assert_eq!(purpose("release", 1, true), Ok(()));
}
```

## Acceptance

**ZIP-DEPLOYMENT-SIGNING-T01.** Wrong domain or key purpose fails.
