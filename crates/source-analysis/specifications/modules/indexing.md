# Atomic index generation

**ZIP-SOURCE-ANALYSIS-INDEXING-001 · v1.1 · Owner:** Source-analysis maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/source-analysis/src/indexing.rs`

## Boundary and inputs

Stage an immutable generation keyed by repository, snapshot commit/tree, analysis profile and exact analyzer and grammar identities. Store the per-path blob and coverage map alongside scoped declarations, references and dependency views. Reusable blob-only parsing artifacts are separate from path- or dependency-bound semantic projections.

## Behavior and failure handling

Verify expected repository and current index revision, artifact digest integrity, the analyzed path set and consumer-required completeness before activation. Commit one expected-revision publication through the composed index store without adding a Storage crate edge. Incomplete runs may emit scoped reports but cannot replace the complete index. Recover uncertain activation using the original generation identity.

## Acceptance

**ZIP-SOURCE-ANALYSIS-INDEXING-T01.** Interrupt before activation, lose acknowledgement after activation and race two writers from the same index revision. Verify previous view or one verified replacement, with no mixed generation or duplicate publication.
