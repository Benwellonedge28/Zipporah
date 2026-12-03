# Comparable regression tests

**ZIP-TESTING-REGRESSION-001 · v1.1 · Owner:** Testing maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/testing/src/regression.rs`

## Boundary and inputs

Pin baseline and candidate inputs, equivalent runner/toolchain, exact fixtures and comparison conditions. Normalize expected status and observed evidence without changing the recorded originals. Distinguish scope changes, new failure, resolved failure and absent baseline.

## Behavior and failure handling

A fixed verdict requires an observed baseline failure and accepted candidate evidence under a qualified comparison. Preserve failed and partial attempts. Environmental differences or unsupported adapters prevent unqualified claims. Require current mandatory regressions separately from the targeted test.

## Acceptance

**ZIP-TESTING-REGRESSION-T01.** Change the toolchain between baseline and candidate with no compatibility rule. Verify the comparison reports unavailable, even with different pass indicators.
