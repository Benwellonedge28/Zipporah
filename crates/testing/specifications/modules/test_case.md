# Stable case metadata

**ZIP-TESTING-TEST-CASE-001 · v1.1 · Owner:** Testing maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/testing/src/test_case.rs`

## Boundary and inputs

Define an immutable case with canonical ID, exact candidate or scope binding, named fixture digest, expected observable result, qualified runner class, required/optional status and declared budgets. Use reviewed case identifiers independent of enumeration order.

## Behavior and failure handling

Validate field types, fixture identity and scope before adding the case. A duplicate ID under a reviewed plan conflicts. Altered expectations or inputs require a new versioned case binding. An accepted case describes a test and issues no effect authority.

## Acceptance

**ZIP-TESTING-TEST-CASE-T01.** Permute three fixtures and confirm IDs remain stable. Insert a conflicting duplicate and reject the entire suite candidate before any run.
