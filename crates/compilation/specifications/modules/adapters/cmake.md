# CMake build adapter

**ZIP-COMPILATION-ADAPTERS-CMAKE-001 · v1.1 · Owner:** Compilation maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/compilation/src/adapters/cmake.rs`

## Boundary and inputs

Bind source snapshot, generator, compiler and linker identities, configure arguments, target and approved build parent. Prepare a private build directory and keep configure and build attempts distinct under one plan. Pin build inputs and generated metadata referenced by later stages.

## Behavior and failure handling

Only an accepted configure observation for the exact inputs can enable the build stage. Stale generated metadata requires fresh configuration. Never reuse a failed stage directory as a qualified cache output. Both phases require admitted rooted paths and controlled environment.

## Acceptance

**ZIP-COMPILATION-ADAPTERS-CMAKE-T01.** Fail configuration after partial files are written. Verify build and cache promotion never run. Change the generator after a successful configure and require a new staged configuration.
