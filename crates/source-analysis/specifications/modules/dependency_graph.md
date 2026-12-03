# Pinned source dependency graph

**ZIP-SOURCE-ANALYSIS-DEPENDENCY-GRAPH-001 · v1.1 · Owner:** Source-analysis maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/source-analysis/src/dependency_graph.rs`

## Boundary and inputs

Project dependencies from reviewed manifests and qualified import results for one snapshot. Label each edge with source path/span or manifest entry, resolution status and target key when known. Preserve unresolved imports as observations without fabricated targets.

## Behavior and failure handling

Build within admitted node and edge envelopes. Traverse only authorized resolved nodes when detecting strongly connected components. Order components and their members by canonical key. Unknown, excluded or unvisited edges make global acyclicity unproven. Index publication belongs to the index owner.

## Acceptance

**ZIP-SOURCE-ANALYSIS-DEPENDENCY-GRAPH-T01.** Use a resolved two-node cycle and a separate unresolved import. Report the observed cycle and uncertain import. Removing access to a cycle member prevents a complete global claim.
