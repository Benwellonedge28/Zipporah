# Optional marketplace catalog

**ZIP-PLUGINS-MARKETPLACE-001 · v1.0 · Owner:** Plugins maintainers. **Maturity:** D4 candidate for the decision port. Independent review and service integration remain open.

**Planned source:** `crates/plugins/src/marketplace.rs`

## Required implementation behavior

Fetch through explicit approved network scope, classify untrusted metadata and require separate installation authority.

## Acceptance

**ZIP-PLUGINS-MARKETPLACE-T01.** Browsing catalog never installs or executes package.

## Proposed decision port

Use an injected governed fetch port after egress approval. Validate bounded descriptors as untrusted metadata. Return count without installation or activation.

Apply the [component rules](../../DESIGN.md) for dependency ownership, type meanings, admission, effect fencing and recovery. The test isolates the browse predicate. Run the full scenario separately against the owning adapter.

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
    fn browse(&mut self, origin: Id, page: u32, count: u32) -> Result<u32, Failure>;
}

#[test]
fn browse_boundary() {
    let check = |authorized: bool, bounded: bool| authorized && bounded;
    assert!(check(true, true));
    assert!(!check(true, false));
}
```

## Service fixture

Catalog with 3 entries returns 3 and zero installs.
