# Qualified language adapter registry

**ZIP-SOURCE-ANALYSIS-ADAPTERS-MOD-001 · v1.1 · Owner:** Source-analysis maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/source-analysis/src/adapters/mod.rs`

## Boundary and inputs

Accept an immutable language selection, requested feature set, registry revision and live admission. Resolve approved adapter, edition, grammar and options in configured order with stable identity ties. Composition grants any required service separately.

## Behavior and failure handling

Require all mandatory features before dispatch. Use generic fallback only if the caller permits narrower text-only output. An unavailable or unsupported required feature never becomes a verified empty projection. Keep adapter results bounded and validate their snapshot and coordinate basis before ingestion.

## Acceptance

**ZIP-SOURCE-ANALYSIS-ADAPTERS-MOD-T01.** Remove the qualified parser and request syntax once with and once without permissive fallback. Expect text-only coverage in the first case and a typed unavailable result in the second.
