# JavaScript source adapter

**ZIP-SOURCE-ANALYSIS-ADAPTERS-JAVASCRIPT-001 · v1.1 · Owner:** Source-analysis maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/source-analysis/src/adapters/javascript.rs`

## Boundary and inputs

Read the pinned original blob and bind grammar edition, source/module mode, resolver configuration and qualified local input identities. The [adapter selector](mod.md) owns enrollment and the parse budget and snapshot checks apply before dispatch.

## Behavior and failure handling

Distinguish static literal dependencies from dynamic import expressions and dynamic property dispatch. Report unresolved generated sources and package targets without executing scripts or bundlers. Return coverage and exact provenance, validating source spans before ingestion. An unavailable mandatory input blocks the affected projection. Cancellation discards unverified output.

## Acceptance

**ZIP-SOURCE-ANALYSIS-ADAPTERS-JAVASCRIPT-T01.** Compare a resolvable static import with a computed dynamic import. Only the static case can contribute a confirmed module edge.
