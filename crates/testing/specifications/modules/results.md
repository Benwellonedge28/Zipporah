# Observed result model

**ZIP-TESTING-RESULTS-001 · v1.1 · Owner:** Testing maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/testing/src/results.rs`

## Boundary and inputs

Store an immutable attempt record with candidate digest, stable case ID, attempt ID, runner edition, exact status, normalized report reference and evidence scope. Distinguish Passed, Failed, TimedOut, Skipped, Blocked and Unresolved. Bind parsed results to actual observed runner receipt.

## Behavior and failure handling

Check candidate and attempt ownership before accepting. An exact receipt replay reuses the existing result. Different outcomes under the same identity conflict. A later attempt keeps its own record, and derived status cannot erase evidence of an earlier failure. Unknown external effects remain independent from assertion status.

## Acceptance

**ZIP-TESTING-RESULTS-T01.** Record a failed attempt then a passing authorized retry. Both remain readable with separate identities. Replay the second receipt and ensure it is counted once.
