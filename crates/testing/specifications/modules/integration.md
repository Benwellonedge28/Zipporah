# Qualified component integration tests

**ZIP-TESTING-INTEGRATION-001 · v1.1 · Owner:** Testing maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/testing/src/integration.rs`

## Boundary and inputs

Bind exact component editions, expected protocol shape, fixtures, target scope, isolation and simulated or live dependency class. Plan successful and partial-failure observations for the authorized interface. Validate each request against the pinned schema and effect scope.

## Behavior and failure handling

Capture actual boundary observations and cleanup outcomes. A simulated dependency result qualifies only the simulated path. Live runs need separate authorization and matching current evidence. An unobserved or incompatible integration stays unqualified.

## Acceptance

**ZIP-TESTING-INTEGRATION-T01.** Run a passing mock dependency and then an unavailable live dependency. Report mock-only qualification and separate live unavailability, preserving the actual scopes.
