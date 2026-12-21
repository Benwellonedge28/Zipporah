# Resource budget view

**ZIP-CONFIGURATION-RESOURCES-001 · v1.2 candidate · Owner** Configuration maintainers

**Planned source** `crates/configuration/src/resources.rs`

Configuration publishes an immutable revision of validated resource settings. Read from the resolved configuration provided by [validation](validation.md). Include the catalog key, typed normalized value with declared unit, contributing origins, root configuration revision and applied policy revision. A bound can be finite (including zero where allowed), derived, or explicitly inherited with an enforceable ancestor. Missing required keys and contradictory ranges prevent activation. A derived setting carries the scope and meaning of its bound. Resources resolves it against fresh hardware or provider facts; Configuration neither probes hardware nor issues leases.

Apply the [configuration authority rules](../../../../CONFIGURATION_STANDARD.md) before activation. A configuration reload validates the full snapshot and publishes one coherent revision or preserves the prior valid revision. Running work retains the revision it was admitted against for evidence. The live policy and revocation check is still required before any new permit. Looser settings do not extend existing leases. Tighter mandatory restrictions fence affected work under the [resource contract](../../../../RESOURCE_CONTRACT.md) and still allow independently authorized cleanup. Where a key lacks a catalog reload classification, apply a newly validated value to future admissions only; mandatory revocation continues to take effect independently.

Resources depends on Configuration. This module exports configuration-owned data only and has no dependency on the resources crate. Provider credentials live in their existing adapters. Diagnostics identify the responsible key and policy class and omit secrets. Retain provenance under the normal configuration audit policy.

## Runtime installation drain

The [key catalog](../../../../contracts/resources/budget-keys.json) registers `runtime.shutdown_drain_ms` as a positive integer duration in milliseconds. The application composition root passes this typed bound, configuration digest and applicable policy revision to Runtime. Reject an unrepresentable value before activation. Resolve the installed preference with the applicable installation-level administrative ceilings by minimum. The bound covers one installation's drain. A task or assignment policy continues to constrain that task independently, through its own execution deadline. No dependency on hardware discovery or provider reachability is required to resolve the drain bound.

Validate base defaults against their declared schema. For v1 input, stage a v2 copy in memory by retaining all validated v1 values, setting the staged version to 2 and importing only `runtime.shutdown_drain_ms` from the current release's verified and validated [v2 base defaults](../../../../configurations/defaults/limits.toml). Record that release artifact as the inserted key's origin. Validate the complete staged copy against [v2](../../../../configurations/schemas/limits-v2.schema.json) before normal layer resolution. Preserve the original bytes. A missing or invalid release baseline, or a v2 input missing the required key, blocks activation. Rollback requires the retained v1 input and a reader supporting v1. Existing profile and policy inputs retain their own format versions.

Apply a valid reload to a future shutdown operation when it first accepts. An accepted shutdown retains its sampled deadline and configuration provenance through replay and cleanup. Mandatory revocation continues to fence execution and effects under live policy. A reload never reopens intake or extends cleanup authority.

**ZIP-CONFIGURATION-RESOURCES-T01.** Permute unordered inputs and verify the normalized snapshot digest is identical. Reject a workspace network enable under offline organization policy, and keep the previous complete snapshot after an invalid reload. A derived bound and an explicit zero retain distinct representations at the admission boundary. Verify v1 migration keeps original bytes and all old values, records the release origin, and denies a missing v2 key, an invalid v1 key and an unavailable verified baseline. Apply a tighter installed ceiling and reload during an active drain. Confirm only a future operation uses the new bound. See the [drain policy fixtures](../../../../contracts/acceptance/runtime/drain-policy-fixtures.json).

## Typed reload decision

Preserve TOML node types through validation. Numeric schema equality cannot prove integer provenance. After schema, registry and policy checks, revalidate the resolved inclusive page bounds together before swapping a snapshot. A failed reload must leave subsequent admissions on the last valid revision. The following decision isolates the page fields within a serialized installation. Production installation also checks the expected policy revision and replaces the complete configuration atomically.

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Pages {
    revision: u64,
    default: u64,
    maximum: u64,
}
fn install(active: &mut Pages, default: Option<i64>, maximum: Option<i64>) -> Option<()> {
    // Only actual TOML integers supply Some. Reject floats before conversion.
    let default = u64::try_from(default?).ok()?;
    let maximum = u64::try_from(maximum?).ok()?;
    if default == 0 || default > maximum {
        return None;
    }
    let revision = active.revision.checked_add(1)?;
    *active = Pages { revision, default, maximum };
    Some(())
}
#[test]
fn reload() {
    let prior = Pages { revision: 7, default: 10, maximum: 100 };
    let mut active = prior;
    for value in [None, Some(-1), Some(0), Some(101)] {
        assert_eq!(install(&mut active, value, Some(100)), None);
        assert_eq!(active, prior);
    }
    install(&mut active, Some(20), Some(20)).unwrap();
    assert_eq!(active, Pages { revision: 8, default: 20, maximum: 20 });
}
```
