# Admitted model loading

**ZIP-MODELS-LOADER-001 · v1.0 · Owner:** Models maintainers. **Maturity:** D4 candidate for the decision below. Integration and independent review remain open.

**Planned source:** `crates/models/src/loader.rs`

## Required implementation behavior

Verify immutable manifest, device/format, policy and finite memory lease before map/read. Publish handle only after verified initialization.

## Decision and ownership

Pin the immutable manifest and reserve the full memory vector before mapping. Recheck the lease after initialization. On partial failure invalidate the pending handle and retain charged bytes until the adapter confirms release.

Apply the [component decision rules](../../DESIGN.md#decision-rules) before acting on the result. The local enum records the first matching branch. The executable examples use synthetic observations.

```rust
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Decision {
    ExposeHandle,
    Mismatch,
    Unavailable,
    Denied,
    RetainLease,
    AllocationFailed,
}
pub(crate) fn publish_handle(
    manifest_verified: bool,
    device_qualified: bool,
    lease_live: bool,
    initialized: bool,
    cleanup_confirmed: bool,
) -> Decision {
    if !manifest_verified {
        return Decision::Mismatch;
    }
    if !device_qualified {
        return Decision::Unavailable;
    }
    if !lease_live {
        return Decision::Denied;
    }
    if !initialized && !cleanup_confirmed {
        return Decision::RetainLease;
    }
    if !initialized {
        return Decision::AllocationFailed;
    }
    Decision::ExposeHandle
}
#[test]
fn check_publish_handle() {
    assert_eq!(
        publish_handle(true, true, true, true, true),
        Decision::ExposeHandle
    );
    assert_eq!(
        publish_handle(true, true, true, false, false),
        Decision::RetainLease
    );
    assert_eq!(
        publish_handle(true, true, true, false, true),
        Decision::AllocationFailed
    );
}
```

## Acceptance

**ZIP-MODELS-LOADER-T01.** Allocation failure returns cleanup status and no usable handle.
