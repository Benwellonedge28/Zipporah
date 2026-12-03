# Actual build checks

**ZIP-COMPILATION-VERIFICATION-001 · v1.1 · Owner:** Compilation maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/compilation/src/verification.rs`

## Boundary and inputs

Combine exact build attempt, supported toolchain and target, actual stage receipts, required checks and immutable artifact manifest. Verify artifact scope, declared types and digests before final qualification. Keep inspection, completeness, exit and cleanup evidence separate.

## Behavior and failure handling

Return accepted, failed or blocked with scoped evidence. An unsupported platform or missing artifact keeps the corresponding gate blocked. A manifest name alone or successful build report for another revision never qualifies current output. Qualification does not publish a release.

## Acceptance

**ZIP-COMPILATION-VERIFICATION-T01.** Supply a correctly named but altered artifact, a stale attempt receipt and an exact accepted bundle. Only the last passes the qualified output gate.
