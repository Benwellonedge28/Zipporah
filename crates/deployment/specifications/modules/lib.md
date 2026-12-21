# Deployment service facade

**ZIP-DEPLOYMENT-LIB-001 · v1.0 · Owner:** Deployment maintainers. **Maturity:** D4 candidate for the local decision below. Integration and independent review remain open.

**Planned source:** `crates/deployment/src/lib.rs`

## Required implementation behavior

Expose artifact, verification, strategy and release ports. Linking or compiling grants no deployment permission.

## Local decision v1

Expose immutable artifact identity through the read facade. Keep provider handles and the release constructor in the authenticated coordinator. Metadata inspection accepts no provider, key or grant and causes no staging.

Apply the [component boundary and evidence rules](../../DESIGN.md#local-decision-boundary) before invoking `inspect`. This example defines the internal decision signature, branch order and expected values. It uses synthetic inputs and cannot establish live service behavior.

```rust
pub(crate) fn inspect(manifest: &[u8; 32]) -> [u8; 32] {
    *manifest
}
#[test]
fn example() {
    assert_eq!(inspect(&[7; 32]), [7; 32]);
}
```

## Acceptance

**ZIP-DEPLOYMENT-LIB-T01.** Facade can inspect artifact identity without contacting provider.
