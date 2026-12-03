# Qualified control-flow model

**ZIP-SOURCE-ANALYSIS-CONTROL-FLOW-001 · v1.1 · Owner:** Source-analysis maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/source-analysis/src/control_flow.rs`

## Boundary and inputs

Consume a validated syntax observation and exact routine key. Return nodes for entry, statements, branches, joins, exits and explicit unknown regions. Assign identifiers in source preorder with deterministic synthetic-node roles. Each edge carries kind and originating span or typed synthetic reason.

## Behavior and failure handling

Construct only the edges the enrolled language mode supports. Validate each endpoint against the routine graph, and keep exceptional or dynamic transitions unknown when evidence is incomplete. Bound node and edge growth before allocating. Exhaustion yields a partial observation with its frontier. This projection is stateless and publishes via indexing.

## Acceptance

**ZIP-SOURCE-ANALYSIS-CONTROL-FLOW-T01.** Use a two-way branch and an unsupported statement. Verify the branch has both modeled successors and the unsupported statement has an explicit unknown transition. A truncated graph cannot prove reachability absence.
