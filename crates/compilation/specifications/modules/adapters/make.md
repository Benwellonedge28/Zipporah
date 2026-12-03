# Make build adapter

**ZIP-COMPILATION-ADAPTERS-MAKE-001 · v1.1 · Owner:** Compilation maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/compilation/src/adapters/make.rs`

## Boundary and inputs

Bind the approved makefile and included inputs, target names, exact toolchain and normalized argument and environment evidence. Resolve only reviewed target actions. Treat recipes as workload code and keep configuration, inputs and resulting receipts scoped to this plan.

## Behavior and failure handling

Run the selected build in qualified containment with bounded processes, write paths and network policy. Recipe output cannot grant new effects. A missing target or unsupported control blocks the build before launch. Success needs actual stage receipts and required output verification.

## Acceptance

**ZIP-COMPILATION-ADAPTERS-MAKE-T01.** Use a synthetic recipe that requests an unapproved file read and verify denial at containment. Verify the failure is recorded and never supplies a qualified artifact.
