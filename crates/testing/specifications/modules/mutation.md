# Isolated mutation testing

**ZIP-TESTING-MUTATION-001 · v1.1 · Owner:** Testing maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/testing/src/mutation.rs`

## Boundary and inputs

Build a bounded local set of reviewed synthetic mutants tied to one disposable fixture, exact baseline digest and allowed transformations. Stage each mutant separately with stable identity. Record whether compilation and the diagnostic test itself are valid before interpreting any outcome.

## Behavior and failure handling

Count a mutant as killed only when a qualified test detects the intended injected behavioral change. Compilation failure, invalid setup and nonexecution have separate statuses. Never mutate a reviewed branch or let generated transformations acquire new effects. Reclaim only owned stages after settlement.

## Acceptance

**ZIP-TESTING-MUTATION-T01.** Run one valid synthetic mutant and one invalid candidate that fails preparation. Observe valid detected or surviving status only for the first and preserve invalid status for the second.
