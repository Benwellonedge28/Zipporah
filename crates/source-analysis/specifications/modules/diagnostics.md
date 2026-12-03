# Stable source diagnostics

**ZIP-SOURCE-ANALYSIS-DIAGNOSTICS-001 · v1.1 · Owner:** Source-analysis maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/source-analysis/src/diagnostics.rs`

## Boundary and inputs

Validate every diagnostic's repository, snapshot, blob and grammar binding before normalization. Require a registered code, severity and source span or explicit absence. Convert adapter offsets only with a qualified coordinate mapping for the exact original bytes.

## Behavior and failure handling

A malformed or foreign span becomes an invalid diagnostic observation without being inserted into span indexes. Apply a bounded field allowlist and redact private source payload. Sort by path, span presence and offsets, severity and code, with a stable bounded tie-break based on normalized evidence. Mark truncation explicitly.

## Acceptance

**ZIP-SOURCE-ANALYSIS-DIAGNOSTICS-T01.** Submit a wrong-blob span and out-of-bounds offsets. Neither can reference a source node. Permute valid observations and verify identical normalized ordering; force the cap and observe explicit truncation.
