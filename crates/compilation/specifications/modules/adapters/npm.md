# npm build adapter

**ZIP-COMPILATION-ADAPTERS-NPM-001 · v1.1 · Owner:** Compilation maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/compilation/src/adapters/npm.rs`

## Boundary and inputs

Pin Node and package tool identities, approved workspace, immutable lock evidence, selected tasks and expected outputs. Separate dependency resolution, approved script activity and build-stage observations. Treat project scripts as untrusted workload code.

## Behavior and failure handling

Execute approved scripts only under qualified containment and exact scope. There is no implicit network fetch, host secrets inheritance or permission to write outside staging. Verify the resolved graph and outputs before promotion. A skipped mandatory stage cannot count as passing.

## Acceptance

**ZIP-COMPILATION-ADAPTERS-NPM-T01.** Run a synthetic script attempting a read of a private canary and an unapproved path operation. Verify they are denied and no raw canary is disclosed in output or diagnostics.
