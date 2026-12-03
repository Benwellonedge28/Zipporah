# Classified call relationships

**ZIP-SOURCE-ANALYSIS-CALL-GRAPH-001 · v1.1 · Owner:** Source-analysis maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/source-analysis/src/call_graph.rs`

## Boundary and inputs

Project call sites from a validated routine and scoped reference observations. Each edge records caller, exact source span, resolution class and target where verified. Distinguish Direct, Candidate and Unresolved. Canonical ordering uses caller key, call-site span, edge class and target key.

## Behavior and failure handling

Emit Direct only when the syntax dispatch mode and qualified resolution prove a single direct target. Dynamic or unresolved dispatch remains Candidate or Unresolved even if only one likely target is visible. Enforce edge and traversal envelopes before materializing expansions. Preserve missing scope and unknown targets in coverage.

## Acceptance

**ZIP-SOURCE-ANALYSIS-CALL-GRAPH-T01.** Analyze a direct call and a function-valued invocation. Only the first produces a confirmed direct edge. Input permutation preserves canonical edge order.
