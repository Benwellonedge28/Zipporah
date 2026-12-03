# Versioned symbol lookup

**ZIP-SOURCE-ANALYSIS-SYMBOL-TABLE-001 · v1.1 · Owner:** Source-analysis maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/source-analysis/src/symbol_table.rs`

## Boundary and inputs

Index validated declarations by language's qualified identifier comparison rule, snapshot and enclosing scope. Preserve the full symbol key and independent authority for each returned record. Ordering of equally eligible definitions is canonical and does not break semantic ties.

## Behavior and failure handling

Require lookup against one current authorized index generation. Resolve qualified visibility rules before choosing a result. Distinguish absent, ambiguous and unknown due to partial coverage. Apply result bounds and authorization before exposing candidate counts or references.

## Acceptance

**ZIP-SOURCE-ANALYSIS-SYMBOL-TABLE-T01.** Return two equally visible declarations from one scope as ambiguous, then omit scope coverage and verify a missing result is unknown. Confirm no candidate from a separate workspace is visible.
