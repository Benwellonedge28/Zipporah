# Content-addressed layering

**ZIP-STORAGE-OBJECTS-MOD-001 · v1.1 · Owner:** Storage maintainers. **Maturity:** D3 file contract draft.

**Planned source:** `crates/storage/src/objects/mod.rs`

## Required implementation behavior

Expose immutable object IDs, staging and verified open. Keep metadata activation separate from temporary bytes and never imply reference existence from a staged path.

## Decision and failure order

Keep staged pins distinct from committed object links. Lookup requires a scoped metadata reference in a committed view. Missing links are NotFound for an authorized reader. A live link to absent bytes is Corrupt and blocks the affected operation.

## Acceptance

**ZIP-STORAGE-OBJECTS-MOD-T01.** Attempt reading by an unpromoted reference and verify safe unavailable status.

Attempt lookup before promotion, after promotion and after linking. Only the last may succeed. Remove linked bytes in an isolated fixture and require Corrupt.

The [offline model](../../../../../contracts/acceptance/storage/model.rs) exercises `fix_001_publication` as a partial example. Run the full acceptance case against the owning implementation before claiming conformance.

See the [disk test procedure](../../../../../contracts/acceptance/storage/disk/README.md) for the process interruption cases, exact observations and limits of the single-object fixture.

Before D4, review this file against the component's owning API, error and resource contracts. Define any remaining concrete Rust types, dependencies and fixtures at their respective boundaries. Record independent design review and validation before D5.
