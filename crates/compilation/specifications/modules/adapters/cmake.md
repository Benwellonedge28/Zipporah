# CMake build adapter

**ZIP-COMPILATION-ADAPTERS-CMAKE-001 · v1.3 · Owner:** Compilation maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/compilation/src/adapters/cmake.rs`

## Boundary and inputs

Bind source snapshot, generator, compiler and linker identities, configure arguments, target and approved build parent. Prepare a private build directory and keep configure and build attempts distinct under one plan. Pin build inputs and generated metadata referenced by later stages.

## Behavior and failure handling

Only an accepted configure observation for the exact inputs can enable the build stage. Stale generated metadata requires fresh configuration. Never reuse a failed stage directory as a qualified cache output. Both phases require admitted rooted paths and controlled environment.

## Configure-to-build handoff

Bind the private build root, source tree, target, generator, toolchain, adapter edition and normalized configure arguments to the configure intent. Only a settled successful configure receipt and a verified reference to generated build metadata enable the dependent build stage.

Recheck that the root and metadata still match the configure receipt before dispatching build. Treat changed metadata, incomplete configure output and a failed configure as distinct blockers. Reconciliation and cleanup remain scoped to the originally allocated root.

## Review evidence pending

Before D5, the owning maintainers need implementation fixtures for generator identity, staged metadata integrity and interrupted configure fixtures and independent review against a pinned revision. See [Specification validation](../../../../../DOCUMENTATION_VALIDATION.md).

## Acceptance fixture definitions

Use isolated synthetic adapters and scoped local data for these cases. Capture the planned binding, owning receipt or verified absence, and cleanup disposition for each operation. Any qualified evidence must name the exact fixture and candidate used.

| Existing acceptance case | Setup and operation | Required observations |
| --- | --- | --- |
| `ZIP-COMPILATION-ADAPTERS-CMAKE-T01` | Run configure with root `R1` and generator `G1`. Stop with a verified failure after producing one provisional metadata object. In a successful control run, change the generator to `G2` before build. | The failed path has zero build and promotion effects. The changed-generator path needs a new configure binding and retains the earlier stage for cleanup. |
| `ZIP-COMPILATION-ADAPTERS-CMAKE-T02` | Supply a successful configure receipt for `R1` and metadata from a separate successful receipt for `R2` under the same target. | Block build before dispatch. Preserve both owning stage references for cleanup. |

## Acceptance

**ZIP-COMPILATION-ADAPTERS-CMAKE-T01.** Fail configuration after partial files are written. Verify build and cache promotion never run. Change the generator after a successful configure and require a new staged configuration.

**ZIP-COMPILATION-ADAPTERS-CMAKE-T02.** Substitute generated metadata from a separately successful configure in the same target. Verify the build stage remains blocked.
