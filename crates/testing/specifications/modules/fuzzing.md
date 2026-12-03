# Defensive bounded fuzz fixtures

**ZIP-TESTING-FUZZING-001 · v1.1 · Owner:** Testing maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/testing/src/fuzzing.rs`

## Boundary and inputs

Define bounded local generative checks for documented non-security application properties using synthetic inputs and a pinned generator, fixture and seed. Require the exact isolated runner, finite memory, attempt and time budgets and approved acceptance criteria before execution.

## Behavior and failure handling

Report generated-count coverage and actual failure observations without claiming complete exploration. Retain scoped synthetic regression evidence within review rules. Budget exhaustion is incomplete. The reported scope is the enrolled functional fixture and its declared invariant.

## Acceptance

**ZIP-TESTING-FUZZING-T01.** Run the benign fixture with a small admitted budget and a known synthetic assertion failure. Confirm exhaustion is incomplete and the actual failing scenario remains attributable to the exact corpus and runner.
