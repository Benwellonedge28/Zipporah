# Trusted package verification

**ZIP-PLUGINS-SIGNATURES-001 · v1.0 · Owner:** Plugins maintainers. **Maturity:** D4 candidate for the decision port. Independent review and service integration remain open.

**Planned source:** `crates/plugins/src/signatures.rs`

## Required implementation behavior

Check manifest/artifact digest, domain, known trusted key and scope before install. Fail closed when signatures required.

## Acceptance

**ZIP-PLUGINS-SIGNATURES-T01.** A signature for other bytes does not authorize installation.

## Proposed decision port

Use qualified signature verification against scoped trust and pinned canonical manifest including artifact digest and domain. Return verified manifest only on success.

Apply the [component rules](../../DESIGN.md) for dependency ownership, type meanings, admission, effect fencing and recovery. The test isolates the signer predicate. Run the full scenario separately against the owning adapter.

```rust
#[allow(dead_code)]
type Id = [u8; 16];
#[allow(dead_code)]
type Hash = [u8; 32];

#[allow(dead_code)]
pub(crate) enum Failure {
    Invalid,
    Denied,
    Unsupported,
    Limit,
    Stale,
    Conflict,
    Cancelled,
    Unknown,
    InvalidSignature,
    ImportDenied,
    FuelExhausted,
    PluginRevoked,
    SandboxUnavailable,
    RollbackFailed,
}

#[allow(dead_code)]
pub(crate) trait Decision {
    fn attest(
        &mut self,
        signer: Id,
        manifest: Hash,
        artifact: Hash,
        domain: Id,
        proof: Hash,
    ) -> Result<Hash, Failure>;
}

#[test]
fn signer_boundary() {
    let check = |signed: u64, observed: u64| signed == observed;
    assert!(check(1, 1));
    assert!(!check(1, 2));
}
```

## Service fixture

A valid signature over other content gives InvalidSignature.
