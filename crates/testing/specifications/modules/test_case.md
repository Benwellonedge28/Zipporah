# Stable case metadata

**ZIP-TESTING-TEST-CASE-001 · v1.2 · Owner:** Testing maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/testing/src/test_case.rs`

## Boundary and inputs

Define an immutable case with canonical ID, exact candidate or scope binding, named fixture digest, expected observable result, qualified runner class, required/optional status and declared budgets. Use reviewed case identifiers independent of enumeration order.

## Behavior and failure handling

Validate field types, fixture identity and scope before adding the case. A duplicate ID under a reviewed plan conflicts. Altered expectations or inputs require a new versioned case binding. An accepted case describes a test and issues no effect authority.

## Case identity and execution binding

The reviewed case identity has two parts: a stable caller-supplied case ID within a suite and an immutable revision digest. The revision binds the qualified fixture digest, comparator edition, expectation, runner class, required status and declared budget parameters. The plan binds the exact candidate tree, actual runner edition, scope and effective resource and deadline bounds. Reordering discovery cannot change either binding.

Validate the entire selected suite before dispatch. Reject duplicate case IDs in one plan even if the entries look equivalent. Unsupported fixture or comparator editions block required cases. An approved override may select a different case revision through a new plan. Keep the old revision available for history, but do not apply its results to the current candidate or expectation.

The module owns immutable shape validation, with no durable write or launch on construction. Run a permutation fixture and record unchanged IDs and revision references. Alter only the expected result and verify old attempt evidence is ineligible.

## Acceptance

**ZIP-TESTING-TEST-CASE-T01.** Permute three fixtures and confirm IDs remain stable. Insert a conflicting duplicate and reject the entire suite candidate before any run.
