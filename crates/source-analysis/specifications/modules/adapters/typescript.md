# TypeScript source adapter

**ZIP-SOURCE-ANALYSIS-ADAPTERS-TYPESCRIPT-001 · v1.1 · Owner:** Source-analysis maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/source-analysis/src/adapters/typescript.rs`

## Boundary and inputs

Read the pinned original blob and bind grammar and compiler editions, effective settings digest, pinned inputs and reference project identities. The [adapter selector](mod.md) owns enrollment and the parse budget and snapshot checks apply before dispatch.

## Behavior and failure handling

Use type observations only when bound to the same source and settings. Keep JavaScript emit separate from original source coordinates. Unavailable typed adapter capability yields syntax-only coverage if independently qualified. Return coverage and exact provenance, validating source spans before ingestion. An unavailable mandatory input blocks the affected projection. Cancellation discards unverified output.

## Acceptance

**ZIP-SOURCE-ANALYSIS-ADAPTERS-TYPESCRIPT-T01.** Change module or type-checker options with identical source bytes. Discard the old type result and keep missing new evidence unresolved.
