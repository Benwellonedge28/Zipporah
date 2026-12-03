# Hermetic build environment

**ZIP-COMPILATION-ENVIRONMENT-001 · v1.1 · Owner:** Compilation maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/compilation/src/environment.rs`

## Boundary and inputs

Use an enrolled immutable allowlist and versioned value declarations to construct the build environment. Bind output-affecting inputs to the reviewed build identity. Keep credential references opaque and exclude secret material from cached digests, diagnostics and application state.

## Behavior and failure handling

Do not inherit host credentials, proxy settings or ambient executable search state. If an authorized build depends on secret-derived behavior without an approved stable nonsecret identity, disable reuse for that build. A missing required scoped value blocks preparation. Keep actual effects under qualified containment.

## Acceptance

**ZIP-COMPILATION-ENVIRONMENT-T01.** Insert a synthetic canary in parent state and verify it is absent from the contained fixture, logs and cache key. Change an allowed build-relevant value and verify key invalidation.
