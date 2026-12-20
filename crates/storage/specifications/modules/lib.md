# Storage crate wiring

**ZIP-STORAGE-LIB-001 · v1.1 · Owner:** Storage maintainers. **Maturity:** D3 file contract draft.

**Planned source:** `crates/storage/src/lib.rs`

## Required implementation behavior

Expose storage backend, transactions, schema, object and backup ports. Own no global database. Backends activate only by qualified feature and selected profile.

## Decision and failure order

Construction registers no implicit backend. Only the composition root can supply a qualified profile, store identity and writer lease. Keep backend handles private. Importing a type must never acquire a lock or inspect an environment variable.

## Acceptance

**ZIP-STORAGE-LIB-T01.** Compile the facade without a remote service or implicit file creation.

Compile a downstream consumer using the backend trait without a concrete adapter. Launch in an empty read-only working directory and assert zero attempted file creation.

The offline examples do not exercise this adapter boundary. Run the full acceptance case against the owning implementation before claiming conformance.

Before D4, review this file against the component's owning API, error and resource contracts. Define any remaining concrete Rust types, dependencies and fixtures at their respective boundaries. Record independent design review and validation before D5.
