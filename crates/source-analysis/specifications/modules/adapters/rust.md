# Rust source adapter

**ZIP-SOURCE-ANALYSIS-ADAPTERS-RUST-001 · v1.1 · Owner:** Source-analysis maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/source-analysis/src/adapters/rust.rs`

## Boundary and inputs

Read the pinned original blob and bind Rust edition, target/configuration snapshot, grammar digest and reviewed dependency identities. The [adapter selector](mod.md) owns enrollment and the parse budget and snapshot checks apply before dispatch.

## Behavior and failure handling

Keep conditional items and unexpanded macros separate from confirmed declarations. Admit generated output only when immutable and attributable to a matching reviewed generation; analysis does not run build scripts or procedural macros. Return coverage and exact provenance, validating source spans before ingestion. An unavailable mandatory input blocks the affected projection. Cancellation discards unverified output.

## Acceptance

**ZIP-SOURCE-ANALYSIS-ADAPTERS-RUST-T01.** Index a declared function and an unexpanded macro invocation. Confirm the explicit function only, and report the macro coverage gap.
