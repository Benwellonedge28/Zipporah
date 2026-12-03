# Immutable suite composition

**ZIP-TESTING-TEST-SUITE-001 · v1.2 · Owner:** Testing maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/testing/src/test_suite.rs`

## Boundary and inputs

Build a bounded test suite from exact case and fixture bindings, approved prerequisites and selected target profile. Validate unique IDs, dependency references, resource requirements and required versus optional suites. Canonicalize topological scheduling with stable tie-breaks.

## Behavior and failure handling

Reject cycles and unsupported mandatory inputs before admission. A downstream case cannot run while its required fixture or prerequisite is unresolved. Keep denied, skipped and unavailable cases visible under the original suite identity and never accept them as passes.

## Dependency ordering and execution eligibility

Pin the suite revision, selected profile and required status of every case. Resolve each prerequisite and fixture to a stable identity and exact revision. Validate references and reject cycles before producing the plan. In deterministic topological order, select the lowest canonical case identity among ready vertices. Treat dependency validation and runtime admission as separate steps.

A case becomes eligible only after its own bindings qualify and every mandatory prerequisite has a current qualified pass. Failed, skipped, blocked and unknown prerequisites leave dependents blocked with the original cause reference. Unrelated cases follow their own eligibility and budgets. A required blocked case keeps the suite ineligible for mandatory acceptance. [Execution](execution.md) owns dispatch and collection.

## Review evidence pending

Before D5, the owning maintainers need implementation fixtures for graph validation, readiness and gate propagation against the suite fixtures and independent review against a pinned revision. See [Specification validation](../../../../DOCUMENTATION_VALIDATION.md).

## Acceptance

**ZIP-TESTING-TEST-SUITE-T01.** Provide a case with an unresolved required fixture and one independent case. Deny eligibility for the affected suite gate, and preserve independent eligibility only under its reviewed plan.

**ZIP-TESTING-TEST-SUITE-T02.** Shuffle the same two ready cases and verify the same canonical order. Supply a cyclic prerequisite pair and verify no execution plan is returned for that suite.
