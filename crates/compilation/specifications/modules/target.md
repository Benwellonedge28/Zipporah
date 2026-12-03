# Target capability validation

**ZIP-COMPILATION-TARGET-001 · v1.1 · Owner:** Compilation maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/compilation/src/target.rs`

## Boundary and inputs

Represent normalized target identity, ABI, enabled features and required output kinds. Match target support against exact qualified toolchain and backend editions. Keep host and intended target distinct. Unknown ABI or incompatible feature requirements deny before dispatch.

## Behavior and failure handling

Changing target invalidates prior plan, resource estimate, evidence applicability and cache key. Do not silently substitute the host platform or drop features. Require a qualified cross-target stage or explicit unsupported result. Record what was actually built rather than inferring target from file names.

## Acceptance

**ZIP-COMPILATION-TARGET-T01.** Change the target in a previously accepted plan. Verify recalculated admission and a different cache identity. Submit unsupported ABI and confirm no launch.
