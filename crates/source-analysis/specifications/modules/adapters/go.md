# Go source adapter

**ZIP-SOURCE-ANALYSIS-ADAPTERS-GO-001 · v1.1 · Owner:** Source-analysis maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/source-analysis/src/adapters/go.rs`

## Boundary and inputs

Read the pinned original blob and bind qualified language edition, workspace/module graph, target OS and architecture, build tags and file-selection inputs. The [adapter selector](mod.md) owns enrollment and the parse budget and snapshot checks apply before dispatch.

## Behavior and failure handling

Project active and inactive files separately using the enrolled constraint evaluator. An unsupported target constraint is unknown. Resolve only reviewed local modules; fetching is outside this adapter. Return coverage and exact provenance, validating source spans before ingestion. An unavailable mandatory input blocks the affected projection. Cancellation discards unverified output.

## Acceptance

**ZIP-SOURCE-ANALYSIS-ADAPTERS-GO-T01.** Provide an incompatible platform file and a file with an unsupported constraint. Neither enters the confirmed active-file view.
