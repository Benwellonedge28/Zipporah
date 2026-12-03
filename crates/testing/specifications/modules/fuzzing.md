# Defensive bounded fuzz fixtures

**ZIP-TESTING-FUZZING-001 · v1.3 · Owner:** Testing maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/testing/src/fuzzing.rs`

## Boundary and inputs

Define bounded local generative checks for documented non-security application properties using synthetic inputs and a pinned generator, fixture and seed. Require the exact isolated runner, finite memory, attempt and time budgets and approved acceptance criteria before execution.

## Behavior and failure handling

Report generated-count coverage and actual failure observations without claiming complete exploration. Retain scoped synthetic regression evidence within review rules. Budget exhaustion is incomplete. The reported scope is the enrolled functional fixture and its declared invariant.

## Bounded application invariants

Pin a harmless documented functional invariant, generator edition, seed policy and synthetic input model. Charge generation, fixture execution and retained output to the applicable reviewed budgets. Give each generated case a stable observation binding so repeated delivery counts once.

Retain a qualified failing example and preserve the seed and actual fixture provenance. A generator failure, runner failure and assertion failure are distinct. Enforce the declared test scope and stop as incomplete when a required budget or evidence condition is exhausted.

## Review evidence pending

Before D5, the owning maintainers need implementation fixtures for bounded generation, result attribution and cancellation fixtures and independent review against a pinned revision. See [Specification validation](../../../../DOCUMENTATION_VALIDATION.md).

## Acceptance fixture definitions

Use isolated synthetic adapters and scoped local data for these cases. Capture the planned binding, owning receipt or verified absence, and cleanup disposition for each operation. Any qualified evidence must name the exact fixture and candidate used.

| Existing acceptance case | Setup and operation | Required observations |
| --- | --- | --- |
| `ZIP-TESTING-FUZZING-T01` | Use a deterministic queue of two harmless text-formatting cases. The first returns a qualified assertion failure. Admit one execution so the second remains unrun. | Preserve the observed failure and exact input identity, and report incomplete exploration with one executed example. |
| `ZIP-TESTING-FUZZING-T02` | Use a three-case ordinary text-formatting fixture. Cancel after two qualified observations. | Retain two attributed outcomes and no third launch. Mark the unfinished exploration incomplete. |

## Acceptance

**ZIP-TESTING-FUZZING-T01.** Run the benign fixture with a small admitted budget and a known synthetic assertion failure. Confirm exhaustion is incomplete and the actual failing scenario remains attributable to the exact corpus and runner.

**ZIP-TESTING-FUZZING-T02.** Run a synthetic text-formatting invariant and cancel between qualified examples. Verify the completed examples remain counted and the unfinished run is marked incomplete.
