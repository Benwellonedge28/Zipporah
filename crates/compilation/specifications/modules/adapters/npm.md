# npm build adapter

**ZIP-COMPILATION-ADAPTERS-NPM-001 · v1.2 · Owner:** Compilation maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/compilation/src/adapters/npm.rs`

## Boundary and inputs

Pin Node and package tool identities, approved workspace, immutable lock evidence, selected tasks and expected outputs. Separate dependency resolution, approved script activity and build-stage observations. Treat project scripts as untrusted workload code.

## Behavior and failure handling

Execute approved scripts only under qualified containment and exact scope. There is no implicit network fetch, host secrets inheritance or permission to write outside staging. Verify the resolved graph and outputs before promotion. A skipped mandatory stage cannot count as passing.

## Workspace lifecycle and outputs

Pin Node and package tool editions, selected workspace and tasks, lock digest and permitted lifecycle activity. Represent dependency materialization and each approved script stage with distinct intent and evidence. Only a settled mandatory predecessor can satisfy its stage dependency.

Validate required task outputs against declared workspace-relative identities before sealing. A report claiming an extra script or output cannot amend the approved plan. A changed script policy or lock digest requires revalidation.

## Review evidence pending

Before D5, the owning maintainers need implementation fixtures for workspace attribution, lifecycle policy and report fixtures and independent review against a pinned revision. See [Specification validation](../../../../../DOCUMENTATION_VALIDATION.md).

## Acceptance

**ZIP-COMPILATION-ADAPTERS-NPM-T01.** Run a synthetic script attempting a read of a private canary and an unapproved path operation. Verify they are denied and no raw canary is disclosed in output or diagnostics.

**ZIP-COMPILATION-ADAPTERS-NPM-T02.** Supply a successful task receipt from a different workspace with identical task names. Verify it cannot qualify the selected plan.
