# Build failure taxonomy

**ZIP-COMPILATION-ERROR-001 · v1.3 · Owner:** Compilation maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/compilation/src/error.rs`

## Boundary and inputs

Represent missing toolchain, unsupported target, denied policy, failed exit, timeout, output exhaustion, incomplete artifact and ambiguous outcome as distinct typed observations. Include only scoped safe references. Do not normalize different terminal states into a generic success or retry.

## Behavior and failure handling

A definite prelaunch failure emits no accepted build. An ambiguous dispatch or promotion requires original-intent reconciliation. An observed failure may retain verified diagnostic evidence but cannot qualify cache reuse. Redact adapter errors and preserve cleanup obligations independently from build outcome.

## Failure classification and recovery

Preserve the immutable attempt, stage, failure class and redacted evidence references. Report a verified failed exit even when diagnostics or cleanup are incomplete. Before any permitted retry, reconcile unknown dispatch, cleanup or publication through the original owning intent in [build](build.md) or [cache](cache.md). Unsupported capability or verified integrity failure requires a corrected reviewed plan. A recoverable missing dependency requires current verified materialization in the same locked scope.

## Review evidence pending

Before D5, the owning maintainers need implementation fixtures for failure ordering and owner-led reconciliation after restart and independent review against a pinned revision. See [Specification validation](../../../../DOCUMENTATION_VALIDATION.md).

## Acceptance fixture definitions

Use isolated synthetic inputs. Record the candidate and fixture binding, owning receipt or verified absence of effect, and any outstanding cleanup under the existing acceptance ID.

| Existing acceptance case | Setup and operation | Required observations |
| --- | --- | --- |
| `ZIP-COMPILATION-ERROR-T01` | Inject nonzero exit, verified timeout and zero exit with a missing required artifact in separate attempts. | Preserve the three typed causes and generate zero accepted cache results. |
| `ZIP-COMPILATION-ERROR-T02` | Deliver a verified failed exit along with output exhaustion and pending cleanup. | Keep failure visible with both qualifications, and deny a repeat launch while settlement is pending. |

## Acceptance

**ZIP-COMPILATION-ERROR-T01.** Inject a nonzero compiler exit, timed-out build and missing required artifact under zero exit. Verify distinct statuses and no accepted cache result for any.

**ZIP-COMPILATION-ERROR-T02.** Combine a verified failed exit with output exhaustion and unresolved cleanup. Verify the failed outcome remains visible with both evidence qualifications and that dispatch cannot be repeated while cleanup is pending.
