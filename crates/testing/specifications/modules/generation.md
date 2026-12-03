# Generated test candidates

**ZIP-TESTING-GENERATION-001 · v1.1 · Owner:** Testing maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/testing/src/generation.rs`

## Boundary and inputs

Generate bounded proposed fixtures or expectations from pinned requirements, supported schema and an approved synthetic input model. Record generator identity and version, declared assumptions, provenance and expected review target. Distinguish a suggestion from independently qualified test input.

## Behavior and failure handling

Require review and validation of expectations against the original requirements before activation. A generator cannot certify its own correctness. Do not alter source or run generated cases implicitly. Unqualified or unsupported assumptions remain visible.

## Acceptance

**ZIP-TESTING-GENERATION-T01.** Generate a fixture with an expected value that conflicts with a pinned requirement. Verify it remains a proposal and cannot create an accepted or passed test.
