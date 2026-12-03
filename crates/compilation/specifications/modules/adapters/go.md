# Go build adapter

**ZIP-COMPILATION-ADAPTERS-GO-001 · v1.3 · Owner:** Compilation maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/compilation/src/adapters/go.rs`

## Boundary and inputs

Pin exact Go toolchain identity, target, package selector, feature inputs and immutable module dependency evidence. Use a qualified adapter to bind approved module resolution and any separately enrolled native toolchain. Treat module and native inputs as part of cache identity.

## Behavior and failure handling

Use only the approved local module inputs when network is denied. A missing module yields typed unavailability. An allowed fetch requires exact destination, artifact and current permission. A missing native toolchain cannot silently change the target or build semantics.

## Module and native inputs

Resolve approved package labels against the pinned project, package selection and immutable module inventory. Pin the Go toolchain and the requested build mode. For a plan that includes native inputs, bind the qualified compiler, linker and supporting inputs as part of the stage identity.

Treat unavailable required packages, incompatible build modes and missing native component evidence as blocking conditions. A local module observation must match both its source and content binding. The adapter emits typed records for actual outputs and their target profile.

## Review evidence pending

Before D5, the owning maintainers need implementation fixtures for module binding, native component and target fixtures and independent review against a pinned revision. See [Specification validation](../../../../../DOCUMENTATION_VALIDATION.md).

## Acceptance fixture definitions

Use isolated synthetic adapters and scoped local data for these cases. Capture the planned binding, owning receipt or verified absence, and cleanup disposition for each operation. Any qualified evidence must name the exact fixture and candidate used.

| Existing acceptance case | Setup and operation | Required observations |
| --- | --- | --- |
| `ZIP-COMPILATION-ADAPTERS-GO-T01` | Pin a local-only module inventory with one required object, then remove it. In a separate native-mode plan change only the compiler digest. | Record unavailable and zero fetches for the missing object. The compiler change yields a distinct cache identity. |
| `ZIP-COMPILATION-ADAPTERS-GO-T02` | Keep the approved native build mode and replace the qualified linker proof with an unavailable observation. | Block native launch. The adapter returns no alternative build mode. |

## Acceptance

**ZIP-COMPILATION-ADAPTERS-GO-T01.** Remove one approved local module and verify no automatic fetch attempt. Change an enrolled native compiler for a native build and verify the earlier cache key cannot hit.

**ZIP-COMPILATION-ADAPTERS-GO-T02.** Remove native linker qualification on an approved native-mode plan. Verify it remains blocked rather than receiving a different build mode.
