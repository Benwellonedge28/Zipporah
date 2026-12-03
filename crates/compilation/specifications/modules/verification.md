# Actual build checks

**ZIP-COMPILATION-VERIFICATION-001 · v1.3 · Owner:** Compilation maintainers. **Maturity:** D4 candidate for the scope below.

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

## Qualification snapshot and failure precedence

The snapshot binds the plan and attempt, ordered mandatory-stage identities, qualifying receipt references, artifact rule edition and exact manifest digest when available. Verify each incoming reference before reducing outcomes. Reject evidence after an incompatible epoch or from another attempt. A stale incoming reference does not invalidate independently verified current evidence already held by the owner. When two incompatible authoritative receipts claim the same observation, block that observation and preserve the conflict.

Reduce the qualified snapshot in this order. First identify verified mandatory failures, including a confirmed artifact digest or type mismatch. Then identify missing evidence, unsupported requirements and unresolved settlement. Confirmed violation produces Failed even if other required evidence is still pending. Missing required artifact evidence is Blocked when no violation or terminal failure is independently established. Accepted requires no failure and no blocker. Record typed reasons and outstanding obligations in declared stage and artifact order. Re-evaluation uses a new qualified snapshot and retains the prior verdict reference.

## Review evidence pending

Before D5, the owning maintainers need implementation fixtures for stage receipt and manifest qualification across supported adapters and independent review against a pinned revision. See [Specification validation](../../../../DOCUMENTATION_VALIDATION.md).

## Acceptance fixture definitions

Use isolated synthetic inputs. Record the candidate and fixture binding, owning receipt or verified absence of effect, and any outstanding cleanup under the existing acceptance ID.

| Existing acceptance case | Setup and operation | Required observations |
| --- | --- | --- |
| `ZIP-COMPILATION-VERIFICATION-T01` | Offer separately an altered artifact with a correct name, a stale attempt receipt, and the exact verified bundle for the current settled build. | Only the exact bundle receives Accepted. Preserve the mismatch and stale reasons with case identities. |
| `ZIP-COMPILATION-VERIFICATION-T02` | Combine a verified current stage failure, foreign success and missing cleanup. Repeat without the current failure. | The first verdict is Failed with open cleanup. The second is Blocked. |

## Acceptance

**ZIP-COMPILATION-VERIFICATION-T01.** Supply a correctly named but altered artifact, a stale attempt receipt and an exact accepted bundle. Only the last passes the qualified output gate.

**ZIP-COMPILATION-VERIFICATION-T02.** Supply a current verified failed stage alongside missing cleanup and a foreign success receipt. Verify Failed with a retained cleanup obligation. Remove the current failure and verify Blocked.
