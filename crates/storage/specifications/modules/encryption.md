# Versioned at-rest envelope

**ZIP-STORAGE-ENCRYPTION-001 · v1.1 · Owner:** Storage maintainers. **Maturity:** D3 file contract draft.

**Planned source:** `crates/storage/src/encryption.rs`

## Required implementation behavior

Encryption binds schema, object identity and workspace as authenticated data; keys are opaque references from approved adapters. Persist envelope version, key ID, unique nonce and bounded ciphertext. Reject decryption/tag failure before returning any plaintext.

## Decision and failure order

Use only a qualified envelope adapter. Check workspace authority, format and bounded lengths before key resolution. Bind authenticated context to the expected workspace, schema and object identity. Keep unverified output private until final authentication. Never fall back to an unrelated key.

## Acceptance

**ZIP-STORAGE-ENCRYPTION-T01.** Modified header or cross-workspace reference fails authentication. Restart may read explicitly retained older key version.

Substitute another authorized workspace in the expected context. Require rejection with zero released bytes. Compare with a retained authorized key version and a retired version.

The offline examples do not exercise this adapter boundary. Run the full acceptance case against the owning implementation before claiming conformance.

Before D4, review this file against the component's owning API, error and resource contracts. Define any remaining concrete Rust types, dependencies and fixtures at their respective boundaries. Record independent design review and validation before D5.
