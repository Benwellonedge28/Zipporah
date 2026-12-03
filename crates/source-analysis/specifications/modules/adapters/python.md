# Python source adapter

**ZIP-SOURCE-ANALYSIS-ADAPTERS-PYTHON-001 · v1.1 · Owner:** Source-analysis maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/source-analysis/src/adapters/python.rs`

## Boundary and inputs

Read the pinned original blob and bind grammar edition, approved import roots and scoped package graph. The [adapter selector](mod.md) owns enrollment and the parse budget and snapshot checks apply before dispatch.

## Behavior and failure handling

Analyze source without importing modules or evaluating expressions. Keep runtime bindings, computed imports and unresolved conditional declarations provisional. Statically resolved imports require pinned target identity. Return coverage and exact provenance, validating source spans before ingestion. An unavailable mandatory input blocks the affected projection. Cancellation discards unverified output.

## Acceptance

**ZIP-SOURCE-ANALYSIS-ADAPTERS-PYTHON-T01.** Use a literal static import and a computation selecting a module name. Only the first can produce a resolved source dependency.
