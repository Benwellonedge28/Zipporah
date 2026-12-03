# Text-only source adapter

**ZIP-SOURCE-ANALYSIS-ADAPTERS-GENERIC-001 · v1.1 · Owner:** Source-analysis maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/source-analysis/src/adapters/generic.rs`

## Boundary and inputs

Provide original-byte text matching under a bounded query, result count, admitted byte cap and live deadline. Match query bytes literally; return original half-open offsets, completeness and selected text profile. Invalid UTF-8 can still be examined as bytes where permitted.

## Behavior and failure handling

Check limits between chunks and preserve matches spanning chunk boundaries within the admitted query-buffer envelope. Emit overlapping matches in ascending order if the profile requests them. The fallback emits no syntax nodes, type facts or declarations. Cancelled or truncated output cannot claim complete absence.

## Acceptance

**ZIP-SOURCE-ANALYSIS-ADAPTERS-GENERIC-T01.** Search a synthetic byte blob containing invalid UTF-8 and a match split across two reads. Confirm one original-byte span in the complete run, and verify the result cannot satisfy a symbol requirement.
