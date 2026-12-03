# Zamani source adapter

**ZIP-SOURCE-ANALYSIS-ADAPTERS-ZAMANI-001 · v1.1 · Owner:** Source-analysis maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/source-analysis/src/adapters/zamani.rs`

## Boundary and inputs

Read the pinned original blob and bind exact approved grammar and language revision, adapter edition and explicitly qualified feature schema. The [adapter selector](mod.md) owns enrollment and the parse budget and snapshot checks apply before dispatch.

## Behavior and failure handling

Map returned features and byte spans through the common validators. Unknown grammar revision returns UnsupportedLanguage or UnsupportedAdapter as appropriate; optional text fallback must be explicit. An executable or language name alone qualifies no feature. Return coverage and exact provenance, validating source spans before ingestion. An unavailable mandatory input blocks the affected projection. Cancellation discards unverified output.

## Acceptance

**ZIP-SOURCE-ANALYSIS-ADAPTERS-ZAMANI-T01.** Supply supported syntax evidence and an unknown grammar revision. Accept only the matching enrolled evidence, with no inferred semantic features.
