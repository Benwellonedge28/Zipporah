# Go build adapter

**ZIP-COMPILATION-ADAPTERS-GO-001 · v1.1 · Owner:** Compilation maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/compilation/src/adapters/go.rs`

## Boundary and inputs

Pin exact Go toolchain identity, target, package selector, feature inputs and immutable module dependency evidence. Use a qualified adapter to bind approved module resolution and any separately enrolled native toolchain. Treat module and native inputs as part of cache identity.

## Behavior and failure handling

Use only the approved local module inputs when network is denied. A missing module yields typed unavailability. An allowed fetch requires exact destination, artifact and current permission. A missing native toolchain cannot silently change the target or build semantics.

## Acceptance

**ZIP-COMPILATION-ADAPTERS-GO-T01.** Remove one approved local module and verify no automatic fetch attempt. Change an enrolled native compiler for a native build and verify the earlier cache key cannot hit.
