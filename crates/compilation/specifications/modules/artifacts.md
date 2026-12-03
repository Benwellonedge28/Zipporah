# Artifact integrity and scope

**ZIP-COMPILATION-ARTIFACTS-001 · v1.1 · Owner:** Compilation maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/compilation/src/artifacts.rs`

## Boundary and inputs

Define an immutable artifact entry with normalized scoped output identity, digest, length, mode, target and toolchain provenance. Expected output rules identify required entries and permitted extra classes. Collect only from the pinned staging root under an admitted scan.

## Behavior and failure handling

Verify complete bytes and stable identities before creating immutable references. Deny missing required entries, unsupported object types and unauthorized extras. A valid file can be retained as provisional evidence after a failed build, but cannot count as accepted output. Promotion also requires a verified stage and cleanup disposition.

## Acceptance

**ZIP-COMPILATION-ARTIFACTS-T01.** Produce expected file names with one missing member, altered content or stale prior-run data. Verify none supplies a complete accepted manifest. A qualified receipt names exact immutable bytes.
