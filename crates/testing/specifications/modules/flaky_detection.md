# Preserved flaky attempt history

**ZIP-TESTING-FLAKY-DETECTION-001 · v1.1 · Owner:** Testing maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/testing/src/flaky_detection.rs`

## Boundary and inputs

Permit retries only with a reviewed budget, trusted classification, compatible inputs, applicable deadline and settled preceding attempt. Preserve immutable records for every execution and actual environment. A later passing outcome does not replace the earlier failure.

## Behavior and failure handling

Classify mixed qualified outcomes for comparable inputs as flaky, with counts and applicable policy. A changed fixture, runner or environment is a separate comparison. Flake classification can never satisfy a mandatory stable check unless explicitly qualified by the owning test and release policy.

## Acceptance

**ZIP-TESTING-FLAKY-DETECTION-T01.** Record one failed attempt and one passing retry. Verify both remain visible and the case is classified as flaky rather than a clean pass.
