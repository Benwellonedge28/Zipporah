# Defensive control assertions

**ZIP-TESTING-SECURITY-001 · v1.1 · Owner:** Testing maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/testing/src/security.rs`

## Boundary and inputs

Use harmless local fixtures to verify documented controls, such as redaction of synthetic canaries, access to a dummy scope, revoke-before-effect and denied egress to a test listener. Bind the qualification to exact candidate, adapter, fixture and expected typed denial. Scope avoids production targets and real credentials.

## Behavior and failure handling

Observe the actual boundary receipt rather than trusting output text. Verify protected actions never execute when a required control reports denial. Preserve evidence of missing tests independently from passed controls. Stop or block when fixture isolation is unavailable.

## Acceptance

**ZIP-TESTING-SECURITY-T01.** Use a local test listener and a synthetic canary. Verify no prohibited transfer and no canary value in retained audit. An unavailable check does not qualify the control.
