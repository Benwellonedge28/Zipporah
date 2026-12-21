# Versioned at-rest envelope

**ZIP-STORAGE-ENCRYPTION-001 · v1.1 · Owner:** Storage maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/storage/src/encryption.rs`

## Required implementation behavior

Encryption binds schema, object identity and workspace as authenticated data; keys are opaque references from approved adapters. Persist envelope version, key ID, unique nonce and bounded ciphertext. Reject decryption/tag failure before returning any plaintext.

## Decision and failure order

Use only a qualified envelope adapter. Check workspace authority, format and bounded lengths before key resolution. Bind authenticated context to the expected workspace, schema and object identity. Keep unverified output private until final authentication. Never fall back to an unrelated key.

## Decision contract

Use the key reference recorded in the envelope, including retained read-only versions. The provider owns nonce allocation and final authenticated decryption. A mismatched header or workspace makes authenticated false. Discard private buffers through the provider on any failure.

The [component design](../../DESIGN.md) defines the caller and admission boundary. The example mirrors only the relevant [error variants](error.md). The success type records the next permitted local action. It grants no external authority.

```rust
#![forbid(unsafe_code)]
#[derive(Clone, Copy)]
struct Observation {
    authorized: bool,
    version: u64,
    ciphertext_bytes: u64,
    ceiling: u64,
    retained_key: bool,
    authenticated: bool,
}
#[derive(Debug, Eq, PartialEq)]
enum StorageError {
    Corrupt,
    InvalidLease,
    NotFound,
    Quota,
    Unsupported,
}
#[derive(Debug, Eq, PartialEq)]
struct ReleasePlaintext;
fn decide(
    Observation {
        authorized,
        version,
        ciphertext_bytes,
        ceiling,
        retained_key,
        authenticated,
    }: Observation,
) -> Result<ReleasePlaintext, StorageError> {
    if !authorized {
        return Err(StorageError::InvalidLease);
    }
    if version != 1 {
        return Err(StorageError::Unsupported);
    }
    if ciphertext_bytes > ceiling {
        return Err(StorageError::Quota);
    }
    if !retained_key {
        return Err(StorageError::NotFound);
    }
    if !authenticated {
        return Err(StorageError::Corrupt);
    }
    Ok(ReleasePlaintext)
}
#[test]
fn decisions() {
    let valid = Observation {
        authorized: true,
        version: 1,
        ciphertext_bytes: 48,
        ceiling: 64,
        retained_key: true,
        authenticated: true,
    };
    assert_eq!(decide(valid), Ok(ReleasePlaintext));
    assert_eq!(
        decide(Observation {
            authorized: false,
            ..valid
        }),
        Err(StorageError::InvalidLease)
    );
    assert_eq!(
        decide(Observation {
            version: 2,
            ..valid
        }),
        Err(StorageError::Unsupported)
    );
    assert_eq!(
        decide(Observation {
            ciphertext_bytes: 65,
            ..valid
        }),
        Err(StorageError::Quota)
    );
    assert_eq!(
        decide(Observation {
            retained_key: false,
            ..valid
        }),
        Err(StorageError::NotFound)
    );
    assert_eq!(
        decide(Observation {
            authenticated: false,
            ..valid
        }),
        Err(StorageError::Corrupt)
    );
}
```

## Acceptance

**ZIP-STORAGE-ENCRYPTION-T01.** Modified header or cross-workspace reference fails authentication. Restart may read explicitly retained older key version.

Substitute another authorized workspace in the expected context. Require rejection with zero released bytes. Compare with a retained authorized key version and a retired version.

The offline examples do not exercise this adapter boundary. Run the full acceptance case against the owning implementation before claiming conformance.
