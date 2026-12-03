# Comparable complexity measures

**ZIP-SOURCE-ANALYSIS-COMPLEXITY-001 · v1.1 · Owner:** Source-analysis maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/source-analysis/src/complexity.rs`

## Boundary and inputs

Compute versioned per-routine metrics from fully supported qualified control flow. For the candidate decision-count metric, return one plus the sum of additional successors over one at each supported decision node. Count only control-flow alternatives defined by the enrolled metric profile; exits and ordinary joins add nothing.

## Behavior and failure handling

Use checked arithmetic, preserve metric ID and edition, routine span, grammar and profile. Missing paths, unsupported constructs or exhausted scan budget yield unavailable observation instead of a numeric score. A measured result conveys no policy threshold and is not interchangeable with tools using a different definition.

## Acceptance

**ZIP-SOURCE-ANALYSIS-COMPLEXITY-T01.** Compare a straight-line routine with a binary branch under identical metric policy. Expect 1 and 2 respectively. Inject an unknown branch and verify no complete score.
