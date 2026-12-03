# Tree-sitter grammar bridge

**ZIP-SOURCE-ANALYSIS-ADAPTERS-TREE-SITTER-001 · v1.1 · Owner:** Source-analysis maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/source-analysis/src/adapters/tree_sitter.rs`

## Boundary and inputs

Accept a locally enrolled grammar identified by exact digest, edition and ABI eligibility. Feed bounded pinned original source through the qualified parser port. Repository-supplied grammar and source remain untrusted data.

## Behavior and failure handling

Validate reported spans, node order and syntax errors through syntax_tree. Preserve recovery nodes and partial coverage. Missing, incompatible or unqualified grammar cannot produce a valid tree. Enforce cancellation and bounded execution through the composition port; unsupported interruption requires refusing that adapter for a hard deadline.

## Acceptance

**ZIP-SOURCE-ANALYSIS-ADAPTERS-TREE-SITTER-T01.** Supply a mismatched grammar binding and a valid grammar with malformed syntax. The first denies structural dispatch, and the latter records parse recovery without a complete validity claim.
