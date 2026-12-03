# Symbol identity

**ZIP-SOURCE-ANALYSIS-SYMBOL-001 · v1.1 · Owner:** Source-analysis maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/source-analysis/src/symbol.rs`

## Boundary and inputs

Use a structured key containing repository and snapshot, canonical definition path, language, qualified enclosing scope, kind and original defining span. Keep display name independent of identity. Source definition keys are pinned to a revision; cross-revision correspondence is a separate qualified observation.

## Behavior and failure handling

Create source declarations only from validated structural evidence in the same snapshot. Record synthesized or inferred symbols separately with provenance and coverage. Qualify canonical equality before index insertion. Conflicting records under the same key are not silently overwritten.

## Acceptance

**ZIP-SOURCE-ANALYSIS-SYMBOL-T01.** Index two same-named functions in distinct scopes and an overloaded pair with distinct spans. All remain separate and a changed snapshot cannot reuse their definition keys as current.
