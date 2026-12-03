# C++ source adapter

**ZIP-SOURCE-ANALYSIS-ADAPTERS-CPP-001 · v1.1 · Owner:** Source-analysis maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/source-analysis/src/adapters/cpp.rs`

## Boundary and inputs

Read the pinned original blob and bind dialect, target flags, enrolled compile database digest and template-analysis support. The [adapter selector](mod.md) owns enrollment and the parse budget and snapshot checks apply before dispatch.

## Behavior and failure handling

Treat command text in the compile database as data; derive only approved typed configuration. Preserve unresolved template instantiations, ADL and overload candidates unless the provider supplies compatible evidence. Return coverage and exact provenance, validating source spans before ingestion. An unavailable mandatory input blocks the affected projection. Cancellation discards unverified output.

## Acceptance

**ZIP-SOURCE-ANALYSIS-ADAPTERS-CPP-T01.** Provide a newer unsupported dialect or missing template evidence. Expect unsupported structural mode or explicitly partial semantic coverage respectively.
