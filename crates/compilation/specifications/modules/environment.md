# Hermetic build environment

**ZIP-COMPILATION-ENVIRONMENT-001 · v1.2 · Owner:** Compilation maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/compilation/src/environment.rs`

## Boundary and inputs

Use an enrolled immutable allowlist and versioned value declarations to construct the build environment. Bind output-affecting inputs to the reviewed build identity. Keep credential references opaque and exclude secret material from cached digests, diagnostics and application state.

## Behavior and failure handling

Do not inherit host credentials, proxy settings or ambient executable search state. If an authorized build depends on secret-derived behavior without an approved stable nonsecret identity, disable reuse for that build. A missing required scoped value blocks preparation. Keep actual effects under qualified containment.

## Construction and delivery

Construct the launch environment from an empty map. Resolve only declared keys from their pinned source precedence and edition. Reject conflicting declarations, unsupported values, and a required missing value before emitting a launch binding. Canonicalize nonsecret output-affecting entries in key order with length-delimited fields. Reference sensitive values by grant-scoped opaque handles and allow Terminal to materialize them only for the exact authorized launch. Snapshot logs contain key classifications and allowed provenance.

Where a sensitive value can affect output, require an approved nonsecret semantic identity for reuse. Without one, mark the attempt ineligible for cache lookup and promotion. [Compiler dispatch](compiler.md) must recheck scoped value availability at launch. A value resolved under an obsolete grant or rule revision does not qualify a newly dispatched stage.

## Review evidence pending

Before D5, the owning maintainers need implementation fixtures for provider delivery, field canonicalization and redaction at the launch boundary and independent review against a pinned revision. See [Specification validation](../../../../DOCUMENTATION_VALIDATION.md).

## Acceptance

**ZIP-COMPILATION-ENVIRONMENT-T01.** Insert a synthetic canary in parent state and verify it is absent from the contained fixture, logs and cache key. Change an allowed build-relevant value and verify key invalidation.

**ZIP-COMPILATION-ENVIRONMENT-T02.** Supply the same declared nonsecret entries in a different discovery order and verify the same semantic digest. Remove the approved semantic identity for a secret-dependent build and verify cache lookup and promotion are both unavailable.
