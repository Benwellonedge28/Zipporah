# npm build adapter

**ZIP-COMPILATION-ADAPTERS-NPM-001 · v1.3 · Owner:** Compilation maintainers. **Maturity:** D4 candidate for the scope below.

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

## Acceptance fixture definitions

Use isolated synthetic adapters and scoped local data for these cases. Capture the planned binding, owning receipt or verified absence, and cleanup disposition for each operation. Any qualified evidence must name the exact fixture and candidate used.

| Existing acceptance case | Setup and operation | Required observations |
| --- | --- | --- |
| `ZIP-COMPILATION-ADAPTERS-NPM-T01` | Use a contained synthetic script and mock boundaries that reject access to a dummy private value and a dummy unauthorized destination. | Both effects are denied by the owning test boundaries. Retained diagnostics omit the synthetic canary. No rejected output becomes qualified. |
| `ZIP-COMPILATION-ADAPTERS-NPM-T02` | Select workspace `W1` and task `bundle`. Return a successful `bundle` receipt for `W2`. | Keep `W1` blocked and preserve the original workspace identity on the foreign receipt. |

## Acceptance

**ZIP-COMPILATION-ADAPTERS-NPM-T01.** Run a synthetic script attempting a read of a private canary and an unapproved path operation. Verify they are denied and no raw canary is disclosed in output or diagnostics.

**ZIP-COMPILATION-ADAPTERS-NPM-T02.** Supply a successful task receipt from a different workspace with identical task names. Verify it cannot qualify the selected plan.
