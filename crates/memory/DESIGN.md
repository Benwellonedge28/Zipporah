# Memory crate design

**Contract version** 1.0. Master design §23. Planned implementation.

## Responsibility and dependencies

Validate identity and workspace before insert or search. Deduplicate normalized content within scope. Purge with durable tombstone, projection invalidation and later GC.

First-party dependencies: [foundation](../foundation/DESIGN.md), [storage](../storage/DESIGN.md), [security](../security/DESIGN.md)

- [Memory](../../specifications/0800-memory/memory.md)

## API and data

The operation names below define the crate boundary. Put typed requests, results and record definitions in the modules shown under Source layout. The caller supplies validated identifiers and a deadline where execution can block. Return a typed result. Accept cancellation for long operations and preserve an outcome when cancellation arrives after a durable commit.

- `record(scope, source)`
- `search(scope, query)`
- `export(scope)`
- `purge(scope)`

Record families: MemoryRecord, provenance, sensitivity, expiry, tombstone and access scope. Encode durable records versioned at the storage boundary. Use immutable digest references for payloads and revision-checked writes for mutable state. Bare integers crossing a boundary must have explicit units.

### Primary typed interface

The following contract uses Rust-shaped signatures. Names such as `Result<T>` refer to this crate's typed error result, and adapter-specific handles remain opaque to callers.

- `MemoryRecord { memory_id, workspace_id, visibility_scope, source_ref, sensitivity, retained_until, payload_ref }`
- `Tombstone { memory_id, generation, purge_time }`

- `search(scope: AuthorizedMemoryScope, query: MemoryQuery) -> Result<MemoryPage>`

## Failure, safety and resource limits

Default ephemeral assignment memory unless persistence is enabled by policy. Enforce retention and per-scope quota. Never share across scope by default.

- `ScopeDenied`
- `CapacityExceeded`
- `RetentionConflict`

Report the specific limiting field or missing capability and preserve safe status/evidence. A transient failure is retryable only at a documented idempotent boundary. Revalidate permissions before retries and reconcile uncertain effects before repeating writes.

## Source layout

Keep the master specification's module ownership and move a module only with an approved boundary change.

```text
crates/memory/src/
├── lib.rs
├── error.rs
├── memory.rs
├── record.rs
├── scope.rs
├── store.rs
├── retrieval.rs
├── consolidation.rs
├── compression.rs
├── deduplication.rs
├── expiration.rs
├── forgetting.rs
├── encryption.rs
├── provenance.rs
├── isolation.rs
├── layers/
│   ├── mod.rs
│   ├── working.rs
│   ├── session.rs
│   ├── episodic.rs
│   ├── semantic.rs
│   ├── procedural.rs
│   ├── project.rs
│   ├── repository.rs
│   ├── organization.rs
│   └── archival.rs
└── synchronization.rs
```

## Implementation and acceptance

Implement value types and validation first. Wire the successful path through its typed interface and dependency ports. Add failure and cancellation handling before promoting the feature. Then verify this crate's contract with deterministic and negative fixtures.

Test cross-tenant isolation, expired retrieval and crash during purge.

## Planned source-file contracts

The entries below specify file ownership, required behavior and test cases. The file contracts propose crate-private decisions behind the public operations above. Independent review, provider integration, resource measurements and release approval remain open.

## Shared decision types

These Rust declarations belong in a private module called decision in lib.rs. Expose fields only to crate adapters. The public interface above owns conversion of its domain objects to these reduced inputs. Keys are opaque 32-byte scoped references resolved against a pinned, typed registry. They carry no permission. Validate kinds and reject unknown mandatory tags. Span offsets are zero-based UTF-8 byte offsets with an exclusive end. Milliseconds use trusted Unix time. In-memory layouts have no wire compatibility. Use the owning versioned storage codec for any durable references.

```rust
pub(crate) type Key = [u8; 32];
pub(crate) type Span = std::ops::Range<u64>;
pub(crate) enum Code {
    Denied,
    Invalid,
    Stale,
    Capacity,
    Unavailable,
    Failed,
}
pub(crate) enum Fault {
    Invalid,
    ScopeDenied,
    Capacity,
    CapacityExceeded,
    RetentionConflict,
    Incomplete,
    Corrupt,
    Unavailable,
    Cancelled,
    Stale,
    Incompatible,
    Unsupported,
    MandatoryContextTooLarge,
    TokenizerUnavailable,
    InvalidRelation,
    RevisionConflict,
    QueryLimit,
    StaleIndex,
    UnsupportedQuery,
    CursorExpired,
    UnknownOutcome,
}
pub(crate) enum Layer {
    Working,
    Session,
    Episodic,
    Semantic,
    Procedural,
    Project,
    Repository,
    Organization,
    Archival,
}
pub(crate) struct Scope {
    pub(crate) actor: Key,
    pub(crate) tenant: Key,
    pub(crate) workspace: Key,
    pub(crate) owner: Key,
    pub(crate) epoch: u64,
    pub(crate) layer: Layer,
}
pub(crate) struct Observation {
    pub(crate) id: Key,
    pub(crate) evidence: Vec<Key>,
    pub(crate) derived: bool,
    pub(crate) transform: Option<Key>,
}
pub(crate) struct Record {
    pub(crate) version: u16,
    pub(crate) scope: Scope,
    pub(crate) source: Observation,
    pub(crate) digest: Key,
    pub(crate) sensitivity: Key,
    pub(crate) created_ms: u64,
    pub(crate) expires_ms: u64,
    pub(crate) generation: u64,
    pub(crate) deleted: bool,
}
pub(crate) struct Query {
    pub(crate) terms: Vec<Key>,
    pub(crate) cursor: Option<Key>,
    pub(crate) limit: u64,
}
pub(crate) struct Page {
    pub(crate) records: Vec<Record>,
    pub(crate) cursor: Option<Key>,
}
```

Each planned module defines its own crate-private Decision trait. Methods borrow one exclusive adapter with the authenticated principal, policy epoch, purpose, lease, snapshot, clock and required service handles injected by composition. Bind an immutable snapshot and authorization decision per call. Use the first-party edges above exclusively. Return owned values. No borrowed input survives the call. Helpers operate on already authorized values. The adapter checks live scope before any presence test and again before release or commit.

Reject denial first, then cancellation or deadline expiry, stale pins, invalid data and finally depleted work allowance. Check raw length before decoding. Use the minimum of approved profile, provider and operation limits. Charge input bytes, scratch, counts, iterations and returned allocations before use. Missing bounds disable the operation. Check arithmetic and refuse overflow as Capacity. No unbounded retry or implicit remote fallback. Log only safe class codes and authorized counts.

Read decisions leave no durable state. Poll cancellation between batches. Discard scratch and release leases on all exits. Writers stage without holding locks across provider calls, then compare revision and authorization epoch under one scoped writer fence. Commit root and request receipt together. Cancellation before commitment releases provisional reservations. After commitment recover by the original identity and input digest. On uncertain status return UnknownOutcome and reconcile before replay. Never reuse a receipt for different input. Never restore expired or withdrawn visibility.

Each module includes an isolated Rust test of a local decision. Copy its Rust fence to a temporary case.rs and run `rustc --edition 2021 --test -Dwarnings case.rs -o case && ./case`. The complete scenario still requires the owning implementation, including real storage and service fault injection where applicable.

- [`lib.rs`](specifications/modules/lib.md)
- [`error.rs`](specifications/modules/error.md)
- [`memory.rs`](specifications/modules/memory.md)
- [`record.rs`](specifications/modules/record.md)
- [`scope.rs`](specifications/modules/scope.md)
- [`store.rs`](specifications/modules/store.md)
- [`retrieval.rs`](specifications/modules/retrieval.md)
- [`consolidation.rs`](specifications/modules/consolidation.md)
- [`compression.rs`](specifications/modules/compression.md)
- [`deduplication.rs`](specifications/modules/deduplication.md)
- [`expiration.rs`](specifications/modules/expiration.md)
- [`forgetting.rs`](specifications/modules/forgetting.md)
- [`encryption.rs`](specifications/modules/encryption.md)
- [`provenance.rs`](specifications/modules/provenance.md)
- [`isolation.rs`](specifications/modules/isolation.md)
- [`layers/mod.rs`](specifications/modules/layers/mod.md)
- [`layers/working.rs`](specifications/modules/layers/working.md)
- [`layers/session.rs`](specifications/modules/layers/session.md)
- [`layers/episodic.rs`](specifications/modules/layers/episodic.md)
- [`layers/semantic.rs`](specifications/modules/layers/semantic.md)
- [`layers/procedural.rs`](specifications/modules/layers/procedural.md)
- [`layers/project.rs`](specifications/modules/layers/project.md)
- [`layers/repository.rs`](specifications/modules/layers/repository.md)
- [`layers/organization.rs`](specifications/modules/layers/organization.md)
- [`layers/archival.rs`](specifications/modules/layers/archival.md)
- [`synchronization.rs`](specifications/modules/synchronization.md)
