# Semantic adapter composition

**ZIP-SOURCE-ANALYSIS-SEMANTIC-001 · v1.1 · Owner:** Source-analysis maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/source-analysis/src/semantic.rs`

## Boundary and inputs

Compose syntax, declaration, reference and type observations for one repository snapshot and compatible analyzer configuration. Validate each path's blob and coordinate basis independently. Different adapters may contribute only where qualified compatibility rules identify the same evidence domain.

## Behavior and failure handling

Reject mixed revisions and incompatible editions before constructing semantic graphs. Preserve conflicts without arbitrarily selecting a definition or type. Missing capability produces a narrower coverage claim and cannot supply authoritative empty edges. Canonicalize output order and preserve exact provenance and completeness for consumers.

## Acceptance

**ZIP-SOURCE-ANALYSIS-SEMANTIC-T01.** Combine a current syntax observation with a stale declaration and verify graph construction is rejected. With current evidence but unavailable type analysis, verify the narrow result carries an explicit capability gap.
