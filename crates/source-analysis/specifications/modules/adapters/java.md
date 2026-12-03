# Java source adapter

**ZIP-SOURCE-ANALYSIS-ADAPTERS-JAVA-001 · v1.1 · Owner:** Source-analysis maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/source-analysis/src/adapters/java.rs`

## Boundary and inputs

Read the pinned original blob and bind qualified source level, module/classpath snapshot and exact generated-source evidence. The [adapter selector](mod.md) owns enrollment and the parse budget and snapshot checks apply before dispatch.

## Behavior and failure handling

Resolve only declarations visible in the bound graph. Preserve ambiguous class names and unresolved reflection or generated members separately. No annotation processor or build command runs as part of analysis. Return coverage and exact provenance, validating source spans before ingestion. An unavailable mandatory input blocks the affected projection. Cancellation discards unverified output.

## Acceptance

**ZIP-SOURCE-ANALYSIS-ADAPTERS-JAVA-T01.** Supply an unavailable classpath containing the requested declaration in a prior revision. The current reference remains unresolved.
