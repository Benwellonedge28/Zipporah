# C source adapter

**ZIP-SOURCE-ANALYSIS-ADAPTERS-C-001 · v1.1 · Owner:** Source-analysis maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/source-analysis/src/adapters/c.rs`

## Boundary and inputs

Read the pinned original blob and bind preprocessor profile, language edition, target and reviewed local include roots. The [adapter selector](mod.md) owns enrollment and the parse budget and snapshot checks apply before dispatch.

## Behavior and failure handling

Preserve conditional regions when macro definitions or includes are unavailable. Resolve include identities only through scoped pinned snapshots. Never execute project build steps to infer flags. Return coverage and exact provenance, validating source spans before ingestion. An unavailable mandatory input blocks the affected projection. Cancellation discards unverified output.

## Acceptance

**ZIP-SOURCE-ANALYSIS-ADAPTERS-C-T01.** Remove the macro configuration controlling an include. The dependency remains conditional and the active-branch view is incomplete.
