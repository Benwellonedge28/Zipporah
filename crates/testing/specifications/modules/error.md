# Test failure vocabulary

**ZIP-TESTING-ERROR-001 · v1.1 · Owner:** Testing maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/testing/src/error.rs`

## Boundary and inputs

Expose distinct preflight validation, runner unavailable, timeout, explicit cancellation, malformed report, assertion failure, missing result and unresolved effect outcomes. Keep safe scoped evidence and raw output separate. A transport exit alone cannot supply required report content.

## Behavior and failure handling

Return no pass when mandatory reports are empty, invalid or unavailable. Preserve original failures over retried attempts and current cleanup obligations over observer cancellation. Ambiguous operations remain unresolved until original-identity reconciliation. Redact unauthorized fixture or host details.

## Acceptance

**ZIP-TESTING-ERROR-T01.** Provide zero exit with no report, an invalid report and a failed assertion. Report the distinct reasons and no pass. Then verify a loop timeout remains distinct from completed failure.
