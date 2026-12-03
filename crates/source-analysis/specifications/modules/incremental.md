# Changed-object reanalysis

**ZIP-SOURCE-ANALYSIS-INCREMENTAL-001 · v1.1 · Owner:** Source-analysis maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/source-analysis/src/incremental.rs`

## Boundary and inputs

Compare immutable base and target trees by canonical path, blob and relevant mode. Represent renames as deletion plus addition unless independent identity evidence supports a stronger interpretation. Invalidate old path-bound symbols and dependency edges even when the blob is reused.

## Behavior and failure handling

Use reverse dependencies from the pinned base to collect affected projections, then resolve in stable key order against the target tree. Include affected consumers if search scope or name-resolution environment changed. If affected-set completeness cannot be proven, rebuild the required scope or retain the prior generation with explicit incomplete status. Publish only via indexing.

## Acceptance

**ZIP-SOURCE-ANALYSIS-INCREMENTAL-T01.** Diff a removal, move and changed definition under permuted input order. Compare against a clean rebuild of the target using identical analyzer inputs and confirm stale references disappear. Interrupt and verify no partial activation.
