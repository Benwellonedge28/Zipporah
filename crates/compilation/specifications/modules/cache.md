# Content-addressed build caching

**ZIP-COMPILATION-CACHE-001 · v1.1 · Owner:** Compilation maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/compilation/src/cache.rs`

## Boundary and inputs

Key result metadata by canonical cache format, source tree, adapter and toolchain digests, target/ABI, normalized features and arguments, exact locked dependencies and approved output-affecting environment. Treat cache namespace and reader authority separately from the key. Revocation or a scope mismatch can deny a hit.

## Behavior and failure handling

Publish only complete verified artifact manifests and accepted successful build evidence. Verify references, identity, readability and current policy at reuse. A stale, partial or rejected result is a miss or explicit integrity error. Guard promotion under expected revision and reconcile lost receipt rather than overwriting.

## Acceptance

**ZIP-COMPILATION-CACHE-T01.** Change exactly one target, compiler, feature or environment input and verify a miss each time. Reject a failed build and a damaged artifact even with matching key metadata.
