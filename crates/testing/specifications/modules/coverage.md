# Coverage measurement boundary

**ZIP-TESTING-COVERAGE-001 · v1.1 · Owner:** Testing maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/testing/src/coverage.rs`

## Boundary and inputs

Bind measurements to qualified instrumenter, exact candidate, target profile, executed suite and known denominator. Record covered and total units, measured scope and omissions. Keep incompatible units and partial collection separate.

## Behavior and failure handling

Report incomplete when required reports, shards or mappings are unavailable. Combine compatible shard observations by stable unit identity without double counting. Coverage is an evidence dimension with separate acceptance thresholds and cannot replace correctness or security results.

## Acceptance

**ZIP-TESTING-COVERAGE-T01.** Report a run with a missing shard and duplicated unit in the visible shard. Verify observed units are counted once and completeness remains partial.
