# Test failure vocabulary

**ZIP-TESTING-ERROR-001 · v1.3 · Owner:** Testing maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/testing/src/error.rs`

## Boundary and inputs

Expose distinct preflight validation, runner unavailable, timeout, explicit cancellation, malformed report, assertion failure, missing result and unresolved effect outcomes. Keep safe scoped evidence and raw output separate. A transport exit alone cannot supply required report content.

## Behavior and failure handling

Return no pass when mandatory reports are empty, invalid or unavailable. Preserve original failures over retried attempts and current cleanup obligations over observer cancellation. Ambiguous operations remain unresolved until original-identity reconciliation. Redact unauthorized fixture or host details.

## Independent outcome fields

Return a typed preflight error before any observed run when plan or authority validation fails. After dispatch retain runner disposition, report qualification, assertion verdict and cleanup separately. Cancellation can change the observer response and request supervised stop while the original runtime disposition remains unresolved. [Results](results.md) derives the case outcome, while [execution](execution.md) and Terminal reconcile any pending effects.

## Review evidence pending

Before D5, the owning maintainers need implementation fixtures for outcome projection and supervised settlement conformance and independent review against a pinned revision. See [Specification validation](../../../../DOCUMENTATION_VALIDATION.md).

## Acceptance fixture definitions

Use isolated synthetic inputs. Record the candidate and fixture binding, owning receipt or verified absence of effect, and any outstanding cleanup under the existing acceptance ID.

| Existing acceptance case | Setup and operation | Required observations |
| --- | --- | --- |
| `ZIP-TESTING-ERROR-T01` | Submit zero-exit with no report, zero-exit with a malformed report, qualified failed assertion and verified timeout as separate observations. | Keep the four causes distinct. None qualifies a pass. |
| `ZIP-TESTING-ERROR-T02` | Return verified timeout with a truncated report and unsettled cleanup. | Record timeout, report partial and deny retry until original cleanup settles. |

## Acceptance

**ZIP-TESTING-ERROR-T01.** Provide zero exit with no report, an invalid report and a failed assertion. Report the distinct reasons and no pass. Then verify a loop timeout remains distinct from completed failure.

**ZIP-TESTING-ERROR-T02.** Supply a verified timeout with a truncated report and unsettled cleanup. Verify timeout remains visible, the report stays partial and retry remains ineligible.
