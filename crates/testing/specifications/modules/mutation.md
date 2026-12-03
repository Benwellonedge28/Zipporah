# Isolated mutation testing

**ZIP-TESTING-MUTATION-001 · v1.2 · Owner:** Testing maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/testing/src/mutation.rs`

## Boundary and inputs

Build a bounded local set of reviewed synthetic mutants tied to one disposable fixture, exact baseline digest and allowed transformations. Stage each mutant separately with stable identity. Record whether compilation and the diagnostic test itself are valid before interpreting any outcome.

## Behavior and failure handling

Count a mutant as killed only when a qualified test detects the intended injected behavioral change. Compilation failure, invalid setup and nonexecution have separate statuses. Never mutate a reviewed branch or let generated transformations acquire new effects. Reclaim only owned stages after settlement.

## Mutation classification and denominator

Create each approved harmless behavioral variant of the synthetic fixture under a separate immutable identity bound to baseline, transformation edition and scope. Validate the variant and qualify the original baseline test before using the associated result. Only valid executed variants enter the detected or surviving denominator.

A detected variant requires the planned qualified assertion to observe the intended behavioral difference. Unrelated failure, timeout, invalid variant and unexecuted cases remain separate. Keep the original variant receipts and require cleanup before reusing the owned stage.

## Review evidence pending

Before D5, the owning maintainers need implementation fixtures for transformation scope, classification and baseline fixtures and independent review against a pinned revision. See [Specification validation](../../../../DOCUMENTATION_VALIDATION.md).

## Acceptance

**ZIP-TESTING-MUTATION-T01.** Run one valid synthetic mutant and one invalid candidate that fails preparation. Observe valid detected or surviving status only for the first and preserve invalid status for the second.

**ZIP-TESTING-MUTATION-T02.** Use a benign changed numeric constant and an unrelated runner failure. Verify the runner failure does not count as a detected variant.
