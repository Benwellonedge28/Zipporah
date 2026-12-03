# Exact reference provenance

**ZIP-SOURCE-ANALYSIS-REFERENCE-001 · v1.1 · Owner:** Source-analysis maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/source-analysis/src/reference.rs`

## Boundary and inputs

Bind each reference to verified use-site blob and span, lookup scope and exact semantic generation. Represent Resolved, Ambiguous, Unresolved and Unsupported distinctly. An ambiguous result may contain a bounded ordered candidate list and a completeness indicator.

## Behavior and failure handling

Require a same-generation definition or an independently verified external binding before emitting a resolved edge. A missing or unqualified target cannot be converted into an edge. Keep provisional guesses separate from verified lookup data and preserve access restrictions on returned candidates.

## Acceptance

**ZIP-SOURCE-ANALYSIS-REFERENCE-T01.** Remove the defining node after indexing a use-site and verify target-generation lookup is unresolved. Supply two equally eligible definitions and confirm neither is selected by input order.
