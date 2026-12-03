# Pinned toolchain resolution

**ZIP-COMPILATION-TOOLCHAIN-001 · v1.1 · Owner:** Compilation maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/compilation/src/toolchain.rs`

## Boundary and inputs

Resolve enrolled executable and supporting component identities from exact digest, source trust and qualified version and target observations. Require each mandatory runtime, compiler and linker part used by the plan. Do not trust ambient path or use a version label as a digest.

## Behavior and failure handling

Verify the actual enrolled toolchain through the execution boundary. A missing compiler reports unavailable. Downloading or replacing components requires independent authorization and new review. Toolchain change invalidates relevant build or diagnostic evidence.

## Acceptance

**ZIP-COMPILATION-TOOLCHAIN-T01.** Replace compiler bytes while keeping the visible version unchanged. Verify the old plan cannot dispatch or reuse cache. Remove one required component and verify no implicit install.
