# Generated test candidates

**ZIP-TESTING-GENERATION-001 · v1.2 · Owner:** Testing maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/testing/src/generation.rs`

## Boundary and inputs

Generate bounded proposed fixtures or expectations from pinned requirements, supported schema and an approved synthetic input model. Record generator identity and version, declared assumptions, provenance and expected review target. Distinguish a suggestion from independently qualified test input.

## Behavior and failure handling

Require review and validation of expectations against the original requirements before activation. A generator cannot certify its own correctness. Do not alter source or run generated cases implicitly. Unqualified or unsupported assumptions remain visible.

## Proposal provenance and acceptance

Bind a generated fixture or expectation to the exact reviewed requirement excerpt, allowed data class, generator edition and retained assumptions. Validate against the pinned fixture and case schemas before offering it for review. Attach the candidate and reproducible input model without assigning execution authority.

Promotion to a runnable test requires independent review of scope, expected behavior and fixture provenance. Reject missing or stale requirements and incompatible expected outcomes. [Case definition](test_case.md) owns activation under its current revision.

## Review evidence pending

Before D5, the owning maintainers need implementation fixtures for requirement pinning and independent fixture review fixtures and independent review against a pinned revision. See [Specification validation](../../../../DOCUMENTATION_VALIDATION.md).

## Acceptance

**ZIP-TESTING-GENERATION-T01.** Generate a fixture with an expected value that conflicts with a pinned requirement. Verify it remains a proposal and cannot create an accepted or passed test.

**ZIP-TESTING-GENERATION-T02.** Change a requirement after generation and before review. Verify the old candidate is stale and requires new qualification.
