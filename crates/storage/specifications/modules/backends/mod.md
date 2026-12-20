# Backend selection boundary

**ZIP-STORAGE-BACKENDS-MOD-001 · v1.1 · Owner:** Storage maintainers. **Maturity:** D3 file contract draft.

**Planned source:** `crates/storage/src/backends/mod.rs`

## Required implementation behavior

Map approved backend IDs to adapters only after capability validation. Keep backend-specific storage types outside public domain DTOs and differentiate unsupported from unavailable.

## Decision and failure order

Resolve backend identity before opening a path. A missing feature or capability is Unsupported. Failure to open an otherwise qualified device is Io. A damaged selector is RecoveryRequired. No error path may silently switch engines.

## Acceptance

**ZIP-STORAGE-BACKENDS-MOD-T01.** New or unknown backend ID cannot silently activate memory storage.

Use an unknown ID, disabled feature, unreadable device and invalid selector. Record which adapter was opened and assert no fallback writer.

The offline examples do not exercise this adapter boundary. Run the full acceptance case against the owning implementation before claiming conformance.

Before D4, review this file against the component's owning API, error and resource contracts. Define any remaining concrete Rust types, dependencies and fixtures at their respective boundaries. Record independent design review and validation before D5.
