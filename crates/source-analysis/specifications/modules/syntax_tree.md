# Stable syntax tree references

**ZIP-SOURCE-ANALYSIS-SYNTAX-TREE-001 · v1.1 · Owner:** Source-analysis maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/source-analysis/src/syntax_tree.rs`

## Boundary and inputs

Bind a tree to repository, pinned blob, grammar and adapter edition. Use half-open unsigned byte spans in original input. Validate start ≤ end ≤ byte length. An empty span identifies an insertion point and requires a node kind that permits it. Child intervals must fit the parent.

## Behavior and failure handling

Store nodes in bounded deterministic preorder using the adapter's declared child order. Verify indices, single parent for nonroot nodes, root reachability and absence of cycles before exposing a tree. UTF-8 structured nodes must lie on character boundaries. Keep error or recovery nodes marked and do not promote guessed declarations from those subtrees.

## Acceptance

**ZIP-SOURCE-ANALYSIS-SYNTAX-TREE-T01.** Reject out-of-bounds, cyclic and UTF-8 split-span inputs. Accept an empty recovery span only for a declared kind inside the owning parent and return identical node order on replay.
