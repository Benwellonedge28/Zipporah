# Language identity and feature negotiation

**ZIP-SOURCE-ANALYSIS-LANGUAGE-001 · v1.1 · Owner:** Source-analysis maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/source-analysis/src/language.rs`

## Boundary and inputs

LanguageId is a registered canonical identifier, distinct from aliases, adapter edition and grammar digest. A capability entry binds those four inputs plus an explicit set of features such as Text, Syntax, Declarations, References and Types. An enrolled compatibility entry is required before capabilities from different editions can be combined.

## Behavior and failure handling

Reject conflicting aliases within a registry revision. Advertise only qualified features for the selected input and mode. Text-only observations may expose original-byte matches and diagnostics within scope, with no syntax, symbols or references. Neither enrollment nor selection starts a tool.

## Acceptance

**ZIP-SOURCE-ANALYSIS-LANGUAGE-T01.** Permute registry rows and get identical capability output. Select fallback and confirm every structural feature is absent. Reject two different canonical languages claiming the same registered alias.
