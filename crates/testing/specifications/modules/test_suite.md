# Immutable suite composition

**ZIP-TESTING-TEST-SUITE-001 · v1.1 · Owner:** Testing maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/testing/src/test_suite.rs`

## Boundary and inputs

Build a bounded test suite from exact case and fixture bindings, approved prerequisites and selected target profile. Validate unique IDs, dependency references, resource requirements and required versus optional suites. Canonicalize topological scheduling with stable tie-breaks.

## Behavior and failure handling

Reject cycles and unsupported mandatory inputs before admission. A downstream case cannot run while its required fixture or prerequisite is unresolved. Keep denied, skipped and unavailable cases visible under the original suite identity and never accept them as passes.

## Acceptance

**ZIP-TESTING-TEST-SUITE-T01.** Provide a case with an unresolved required fixture and one independent case. Deny eligibility for the affected suite gate, and preserve independent eligibility only under its reviewed plan.
