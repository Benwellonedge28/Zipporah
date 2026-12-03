# Bounded normalized diagnostics

**ZIP-COMPILATION-DIAGNOSTICS-001 · v1.1 · Owner:** Compilation maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/compilation/src/diagnostics.rs`

## Boundary and inputs

Parse bounded redacted compiler observations using the versioned enrolled adapter format. Bind codes, severity, source revision and qualified spans to the exact build attempt. Preserve unparsed safe evidence and explicit unsupported, malformed or truncated status.

## Behavior and failure handling

Normalize output deterministically without inventing source locations. Redaction happens before model-visible use. Diagnostics do not replace observed stage exit, artifact verification or cleanup. A partial parser result cannot present completeness. Report byte or record budget exhaustion separately.

## Acceptance

**ZIP-COMPILATION-DIAGNOSTICS-T01.** Cut off a synthetic structured compiler report midway. Verify partial or invalid diagnostic status, preserved safe evidence and no inferred success from remaining records.
