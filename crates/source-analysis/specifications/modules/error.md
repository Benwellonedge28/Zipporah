# Analysis failure classes

**ZIP-SOURCE-ANALYSIS-ERROR-001 · v1.1 · Owner:** Source-analysis maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/source-analysis/src/error.rs`

## Boundary and inputs

Expose stable categories for unsupported language or adapter, invalid input or span, budget exhaustion, cancellation, stale revision, adapter failure and unavailable or ambiguous publication. Keep completeness separate from reason. Report only scoped revision and bounded diagnostic references.

## Behavior and failure handling

An adapter timeout records incomplete coverage and its observed reason. Unknown publication must be reconciled by the original generation identity. A stale or failed publication leaves the established generation available. A retry rechecks the snapshot and live admission; it cannot reuse an expired budget. Raw source and adapter output are excluded from public errors.

## Acceptance

**ZIP-SOURCE-ANALYSIS-ERROR-T01.** Interrupt an otherwise successful analysis before the final blob. Verify an incomplete result, no authoritative empty graph and the prior generation still visible.
