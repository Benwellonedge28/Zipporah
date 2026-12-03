# Qualified component integration tests

**ZIP-TESTING-INTEGRATION-001 · v1.3 · Owner:** Testing maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/testing/src/integration.rs`

## Boundary and inputs

Bind exact component editions, expected protocol shape, fixtures, target scope, isolation and simulated or live dependency class. Plan successful and partial-failure observations for the authorized interface. Validate each request against the pinned schema and effect scope.

## Behavior and failure handling

Capture actual boundary observations and cleanup outcomes. A simulated dependency result qualifies only the simulated path. Live runs need separate authorization and matching current evidence. An unobserved or incompatible integration stays unqualified.

## Interface compatibility and evidence

Publish a bounded plan that pairs component revisions, interface and schema editions, expected boundary observations, isolated fixture and dependency class. Treat each actual adapter receipt as scoped to that same pair and the original attempt.

Record actual response classification, unresolved effects and cleanup independently. Interface evolution requires a pinned compatibility rule for comparison. A simulated dependency can qualify the specified simulation only. Local and live results remain separate.

## Review evidence pending

Before D5, the owning maintainers need implementation fixtures for protocol compatibility and scoped dependency evidence fixtures and independent review against a pinned revision. See [Specification validation](../../../../DOCUMENTATION_VALIDATION.md).

## Acceptance fixture definitions

Use isolated synthetic adapters and scoped local data for these cases. Capture the planned binding, owning receipt or verified absence, and cleanup disposition for each operation. Any qualified evidence must name the exact fixture and candidate used.

| Existing acceptance case | Setup and operation | Required observations |
| --- | --- | --- |
| `ZIP-TESTING-INTEGRATION-T01` | Run a synthetic dependency simulation and return qualified success. Prepare a separately scoped live projection whose dependency evidence is unavailable, without performing a live call. | Report the simulation as qualified and the separate dependency assertion as unavailable. No transfer of evidence across scopes. |
| `ZIP-TESTING-INTEGRATION-T02` | Supply equal safe response fields under interface editions `E1` and `E2` without a reviewed compatibility rule. | The comparison remains unavailable even with equal payloads. Preserve both original receipt references. |

## Acceptance

**ZIP-TESTING-INTEGRATION-T01.** Run a passing mock dependency and then an unavailable live dependency. Report mock-only qualification and separate live unavailability, preserving the actual scopes.

**ZIP-TESTING-INTEGRATION-T02.** Submit matching payloads from different interface editions without a compatibility rule. Verify the comparison remains unavailable.
