# Actual build checks

**ZIP-COMPILATION-VERIFICATION-001 · v1.2 · Owner:** Compilation maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/compilation/src/verification.rs`

## Boundary and inputs

Combine exact build attempt, supported toolchain and target, actual stage receipts, required checks and immutable artifact manifest. Verify artifact scope, declared types and digests before final qualification. Keep inspection, completeness, exit and cleanup evidence separate.

## Behavior and failure handling

Return accepted, failed or blocked with scoped evidence. An unsupported platform or missing artifact keeps the corresponding gate blocked. A manifest name alone or successful build report for another revision never qualifies current output. Qualification does not publish a release.

## Qualification record and decision

The [build attempt](build.md) supplies the plan digest, exact candidate and attempt IDs, target, toolchain edition, ordered stage requirements and artifact rules. Terminal is the authority for process exit and settlement. [Artifacts](artifacts.md) supplies the immutable manifest and per-entry qualification. This module records the versioned decision for that attempt and references the required receipts by digest. It consumes a sealed evidence snapshot and performs no dispatch.

| Current mandatory evidence | Decision |
| --- | --- |
| Verified terminal failure or observed violation of an artifact rule | Failed, with every known blocker retained |
| Missing, stale or conflicting receipt, unsupported input, or unresolved required settlement | Blocked |
| All required stages succeeded and settled, and the complete manifest qualified | Accepted |

Match each receipt to its plan stage and original intent before using it. Compare manifest contents to the declared required set and check artifact identity, type and digest through the artifact owner. Ignore unrelated historical observations when calculating the decision. Identical receipt replay contributes once. Conflicting records block the affected requirement pending reconciliation. Only Accepted may be supplied to [cache promotion](cache.md), which still verifies its own publication conditions. Production release acceptance remains with [Verification](../../../../specifications/2100-verification/verification.md).

## Review evidence pending

Before D5, the owning maintainers need implementation fixtures for stage receipt and manifest qualification across supported adapters and independent review against a pinned revision. See [Specification validation](../../../../DOCUMENTATION_VALIDATION.md).

## Acceptance

**ZIP-COMPILATION-VERIFICATION-T01.** Supply a correctly named but altered artifact, a stale attempt receipt and an exact accepted bundle. Only the last passes the qualified output gate.

**ZIP-COMPILATION-VERIFICATION-T02.** Supply a current verified failed stage alongside missing cleanup and a foreign success receipt. Verify Failed with a retained cleanup obligation. Remove the current failure and verify Blocked.
