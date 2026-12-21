# Verification before plugin activation

**ZIP-PLUGINS-LOADER-001 · v1.0 · Owner:** Plugins maintainers. **Maturity:** D4 candidate for the decision port. Independent review and service integration remain open.

**Planned source:** `crates/plugins/src/loader.rs`

## Required implementation behavior

Validate exact package digest, signer, compatibility, policy and sandbox before instantiating. Stage privately and preserve current version on failure.

## Acceptance

**ZIP-PLUGINS-LOADER-T01.** Tampered package never activates.

## Proposed decision port

Match content digest then validate signer, compatibility, live grant and sandbox. Return verified digest for isolated instantiation only.

Apply the [component rules](../../DESIGN.md) for dependency ownership, type meanings, admission, effect fencing and recovery. The test isolates the package predicate. Run the full scenario separately against the owning adapter.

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
    fn verify_package(
        &mut self,
        expected: Hash,
        observed: Hash,
        signer: Id,
        sandbox: Id,
    ) -> Result<Hash, Failure>;
}

#[test]
fn package_boundary() {
    let check = |expected: u64, observed: u64| expected == observed;
    assert!(check(1, 1));
    assert!(!check(1, 2));
}
```

## Service fixture

Alter one byte after approval. Reject before guest construction.
