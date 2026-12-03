# Bounded parse port

**ZIP-SOURCE-ANALYSIS-PARSER-001 · v1.1 · Owner:** Source-analysis maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/source-analysis/src/parser.rs`

## Boundary and inputs

Parse a verified immutable Repository blob under the exact language, grammar digest, adapter edition and normalized analysis options. Bound total input with source_analysis.max_source_bytes. Use the earliest monotonic deadline from source_analysis.max_parse_ms, the admitted lease and the request, with equality expired. Require admitted tree memory and diagnostic budgets.

## Behavior and failure handling

Validate the input as UTF-8 for a UTF-8 adapter without replacing bytes or silently rewriting line endings. Invalid encoding can feed only a separately permitted byte-oriented fallback with raw byte offsets. Complete, Partial and Rejected observations carry the same snapshot binding. Timeout, cancellation and resource exhaustion cannot mark a partial tree complete. Structural observations are usable only after tree validation.

## Acceptance

**ZIP-SOURCE-ANALYSIS-PARSER-T01.** Use a UTF-8 fixture with a multibyte character and a second fixture with invalid encoding. Validate original offsets on the first. On the second return explicit rejection or text-only coverage without a structural span. At the effective deadline assert no complete observation.
