# Deterministic language detection

**ZIP-SOURCE-ANALYSIS-DETECTION-001 · v1.1 · Owner:** Source-analysis maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/source-analysis/src/detection.rs`

## Boundary and inputs

Read a pinned path, bounded original-byte prefix, registry revision and optional authorized language hint. Apply an approved explicit hint first. Otherwise use the profile's registered path and byte recognizers. Record a reason for each candidate within the observation budget.

## Behavior and failure handling

Rank by declared recognition precedence. If equally ranked candidates disagree, return Ambiguous with stable candidate ordering. A uniquely identified language with no qualified parser is DetectedUnavailable. Both can feed explicitly labeled text fallback if policy permits. Do not execute repository code to identify language.

## Acceptance

**ZIP-SOURCE-ANALYSIS-DETECTION-T01.** Present a shared extension with two tied recognizers, then remove the only qualified grammar for an unambiguous hint. Verify distinct detection statuses, deterministic ordering and text-only capabilities in both fallback runs.
