# Type provenance and confidence

**ZIP-SOURCE-ANALYSIS-TYPE-INFORMATION-001 · v1.1 · Owner:** Source-analysis maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/source-analysis/src/type_information.rs`

## Boundary and inputs

Bind each type observation to a current symbol or exact expression span, snapshot, provider and analysis options. Preserve Declared, Inferred, Unresolved and Stale evidence. Store a bounded typed representation and provenance without treating provider display text as a canonical type identity.

## Behavior and failure handling

Validate provider feature and grammar compatibility before joining. Conflicting type observations remain explicit unless the reviewed language rule establishes precedence. Keep stale evidence available only as historical data. Unknown and partial inputs cannot satisfy a required exact type check.

## Acceptance

**ZIP-SOURCE-ANALYSIS-TYPE-INFORMATION-T01.** Supply one current declared type and one stale inferred type. Only current evidence qualifies for the requested result. Remove current evidence and verify unresolved status.
