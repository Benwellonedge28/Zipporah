# Defensive control assertions

**ZIP-TESTING-SECURITY-001 · v1.2 · Owner:** Testing maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/testing/src/security.rs`

## Boundary and inputs

Use harmless local fixtures to verify documented controls, such as redaction of synthetic canaries, access to a dummy scope, revoke-before-effect and denied egress to a test listener. Bind the qualification to exact candidate, adapter, fixture and expected typed denial. Scope avoids production targets and real credentials.

## Behavior and failure handling

Observe the actual boundary receipt rather than trusting output text. Verify protected actions never execute when a required control reports denial. Preserve evidence of missing tests independently from passed controls. Stop or block when fixture isolation is unavailable.

## Defensive control evidence

Define each local control check by exact policy edition, candidate, approved dummy fixture, expected primary boundary receipt and evidence visibility class. Use local synthetic data and harmless policy decisions. Require a qualified containment proof before execution.

Record passed, failed, blocked and skipped per declared check. A denial passes its specific control assertion only when the owning boundary attests the decision and the synthetic effect observer confirms the forbidden effect did not occur. Malformed reports or unavailable observation remain blocked. Apply redaction before emitting evidence.

## Review evidence pending

Before D5, the owning maintainers need implementation fixtures for control receipt coverage, dummy effect observation and redaction fixtures and independent review against a pinned revision. See [Specification validation](../../../../DOCUMENTATION_VALIDATION.md).

## Acceptance

**ZIP-TESTING-SECURITY-T01.** Use a local test listener and a synthetic canary. Verify no prohibited transfer and no canary value in retained audit. An unavailable check does not qualify the control.

**ZIP-TESTING-SECURITY-T02.** Use a benign dummy read against a revoked test grant and simulate loss of its decision receipt. Verify the report remains blocked even if the fixture reports a denial.
