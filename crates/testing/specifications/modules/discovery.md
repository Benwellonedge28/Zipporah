# Pinned case discovery

**ZIP-TESTING-DISCOVERY-001 · v1.1 · Owner:** Testing maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/testing/src/discovery.rs`

## Boundary and inputs

Inspect the exact pinned snapshot, selected toolchain, target and feature scope using qualified enumeration. Use a bounded deterministic traversal and expose stable case IDs or explicitly unavailable discovery. Treat repository strings and generated plan descriptions as untrusted input.

## Behavior and failure handling

Validate every discovered case binding and detect duplicate IDs or inconsistent scope. Bound pages and scopes independently. A limited scan reports a partial result and cannot satisfy a mandatory complete test inventory. No effectful test begins during discovery.

## Acceptance

**ZIP-TESTING-DISCOVERY-T01.** Exhaust a discovery page mid-snapshot and confirm coverage stays partial. Resume from an approved unchanged cursor and verify stable IDs without launching tests.
