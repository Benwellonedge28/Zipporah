# Scoped data-flow observations

**ZIP-SOURCE-ANALYSIS-DATA-FLOW-001 · v1.1 · Owner:** Source-analysis maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/source-analysis/src/data_flow.rs`

## Boundary and inputs

Consume one validated control-flow graph, scoped declarations and capture information at the same revision. For supported reaching-definition analysis, use finite sets of definition keys plus an explicit unknown marker. Bind observations to each node, symbol and analysis edition.

## Behavior and failure handling

Iterate a deterministic worklist over canonical node order. Merge predecessor sets by union, propagate unknown, apply only proven kills and add local writes in qualified evaluation order. Initialize external or unresolved bindings as unknown. Check the admitted transfer and memory envelopes before work. Nonconvergence, unknown aliasing or missing control-flow evidence leaves affected facts partial. Commit no authoritative derived fact from an unfinished fixed point.

## Acceptance

**ZIP-SOURCE-ANALYSIS-DATA-FLOW-T01.** Run a branch that defines a variable twice and verify two reaching definitions at the join. Exhaust the transfer allowance early and verify a partial result with no proof of uniqueness.
