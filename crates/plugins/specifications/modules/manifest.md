# Versioned plugin manifest

**ZIP-PLUGINS-MANIFEST-001 · v1.0 · Owner:** Plugins maintainers. **Maturity:** D4 candidate for the decision port. Independent review and service integration remain open.

**Planned source:** `crates/plugins/src/manifest.rs`

## Required implementation behavior

Declare required interface, entry, imports, data classes, limits and artifact digests. Reject unknown mandatory fields.

## Acceptance

**ZIP-PLUGINS-MANIFEST-T01.** Undeclared host import blocks activation.

## Proposed decision port

Decode strict schema, reject unknown mandatory fields and require positive admitted bounds. Check all actual imports against declarations and return required mask.

Apply the [component rules](../../DESIGN.md) for dependency ownership, type meanings, admission, effect fencing and recovery. The test isolates the imports predicate. Run the full scenario separately against the owning adapter.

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
    fn validate_imports(
        &mut self,
        entry: Id,
        declared: u64,
        required: u64,
        memory_bytes: u64,
        fuel: u64,
    ) -> Result<u64, Failure>;
}

#[test]
fn imports_boundary() {
    let check = |required: u64, declared: u64| required & declared == required;
    assert!(check(1, 3));
    assert!(!check(1, 2));
}
```

## Service fixture

Declared 1 with required 3 gives ImportDenied.
