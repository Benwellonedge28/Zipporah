# Scoped LSP client bridge

**ZIP-SOURCE-ANALYSIS-ADAPTERS-LSP-001 · v1.1 · Owner:** Source-analysis maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/source-analysis/src/adapters/lsp.rs`

## Boundary and inputs

Bind the enrolled server and session to exact workspace, path, blob, document version and negotiated position encoding. Accept only supported read-only analysis requests through composition. Keep document disclosure, server start and network egress separately authorized. Pin protocol interpretation to [LSP 3.17](https://microsoft.github.io/language-server-protocol/specifications/lsp/3.17/specification/).

## Behavior and failure handling

Convert zero-based line and character offsets using the negotiated encoding and the same immutable line map supplied to the server. Reject past-line, split-character, reversed and stale ranges for indexing. If an asynchronous notification cannot be bound to the requested version by trusted correlation, retain it only as unqualified diagnostic evidence. Server messages cannot initiate new tool or workspace operations.

## Acceptance

**ZIP-SOURCE-ANALYSIS-ADAPTERS-LSP-T01.** In a CRLF fixture with a non-BMP character, verify the same span through qualified UTF-8 and UTF-16 offsets; reject a UTF-16 offset inside the surrogate pair. Drop a delayed diagnostic for the previous document revision from current index inputs.
