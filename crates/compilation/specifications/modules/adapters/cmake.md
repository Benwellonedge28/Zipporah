# CMake build adapter

**ZIP-COMPILATION-ADAPTERS-CMAKE-001 · v1.2 · Owner:** Compilation maintainers. **Maturity:** D4 candidate for the scope below.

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

## Acceptance

**ZIP-COMPILATION-ADAPTERS-CMAKE-T01.** Fail configuration after partial files are written. Verify build and cache promotion never run. Change the generator after a successful configure and require a new staged configuration.

**ZIP-COMPILATION-ADAPTERS-CMAKE-T02.** Substitute generated metadata from a separately successful configure in the same target. Verify the build stage remains blocked.
