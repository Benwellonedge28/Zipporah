# Immutable file payload adapter

**ZIP-STORAGE-BACKENDS-FILESYSTEM-001 · v1.1 · Owner:** Storage maintainers. **Maturity:** D3 file contract draft.

**Planned source:** `crates/storage/src/backends/filesystem.rs`

## Required implementation behavior

Store objects in an admitted rooted directory; create private same-volume staging files, verify and sync before atomic promotion. No domain transaction is implemented by filename rename alone.

## Decision and failure order

Reserve space and create a private sibling before streaming. Under the digest gate verify an existing target before reuse. Losing the no-replace race requires reopening the winner under the same protection domain. Fence publication on directory sync failure.

## Acceptance

**ZIP-STORAGE-BACKENDS-FILESYSTEM-T01.** Interrupt before rename and validate no active metadata reference appears; concurrent equal digest converges.

Inject a corrupt winner between staging and promotion. Expect Corrupt, preserve existing bytes and create no link. Repeat with a valid winner and verify one physical target.

The [offline model](../../../../../contracts/acceptance/storage/model.rs) exercises `fix_002_duplicate` as a partial example. Run the full acceptance case against the owning implementation before claiming conformance.

See the [disk test procedure](../../../../../contracts/acceptance/storage/disk/README.md) for the process interruption cases, exact observations and limits of the single-object fixture.

Before D4, review this file against the component's owning API, error and resource contracts. Define any remaining concrete Rust types, dependencies and fixtures at their respective boundaries. Record independent design review and validation before D5.
