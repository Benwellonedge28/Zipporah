# Search crate design

**Contract version** 1.0. Master design §25. Planned implementation.

## Responsibility and dependencies

Build incremental generation, atomically promote when complete, apply ACL before retrieval, then combine ranks deterministically. Preserve lexical mode on missing embedding service.

First-party dependencies: [foundation](../foundation/DESIGN.md), [storage](../storage/DESIGN.md)

- [Memory](../../specifications/0800-memory/memory.md)
- [Knowledge](../../specifications/0900-knowledge/knowledge.md)

## API and data

The operation names below define the crate boundary. Put typed requests, results and record definitions in the modules shown under Source layout. The caller supplies validated identifiers and a deadline where execution can block. Return a typed result. Accept cancellation for long operations and preserve an outcome when cancellation arrives after a durable commit.

- `index_revision(snapshot)`
- `query(criteria)`
- `drop_scope(scope)`

Record families: Index manifest, postings, symbol keys, embedding version and result cursor. Encode durable records versioned at the storage boundary. Use immutable digest references for payloads and revision-checked writes for mutable state. Bare integers crossing a boundary must have explicit units.

### Primary typed interface

The following contract uses Rust-shaped signatures. Names such as `Result<T>` refer to this crate's typed error result, and adapter-specific handles remain opaque to callers.

- `Query { scope, generation?, kind, text, limit, cursor? }`
- `SearchHit { source_ref, byte_span, score, explanation }`
- `IndexGeneration { source_revision, version, analyzer_digest }`

- `query(criteria: Query) -> Result<SearchPage>`

## Failure, safety and resource limits

Apply `search.max_results` and use an opaque generation-bound cursor; keep incompatible embedding dimensions in separate indexes. Private indexes inherit source retention.

- `StaleIndex`
- `UnsupportedQuery`
- `CursorExpired`

Report the specific limiting field or missing capability and preserve safe status/evidence. A transient failure is retryable only at a documented idempotent boundary. Revalidate permissions before retries and reconcile uncertain effects before repeating writes.

## Source layout

Keep the master specification's module ownership and move a module only with an approved boundary change.

```text
crates/search/src/
├── lib.rs
├── error.rs
├── query.rs
├── index.rs
├── document.rs
├── ingestion.rs
├── lexical/
│   ├── mod.rs
│   ├── tokenizer.rs
│   ├── inverted_index.rs
│   └── ranking.rs
├── semantic/
│   ├── mod.rs
│   ├── embeddings.rs
│   ├── vector.rs
│   ├── similarity.rs
│   └── index.rs
├── hybrid/
│   ├── mod.rs
│   ├── fusion.rs
│   └── reranking.rs
├── code_search.rs
├── filters.rs
├── incremental.rs
└── persistence.rs
```

## Implementation and acceptance

Implement value types and validation first. Wire the successful path through its typed interface and dependency ports. Add failure and cancellation handling before promoting the feature. Then verify this crate's contract with deterministic and negative fixtures.

Check index restart, stable ranking and permission filtered snippets.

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
pub(crate) struct Document {
    pub(crate) id: Key,
    pub(crate) revision: Key,
    pub(crate) digest: Key,
    pub(crate) scope: Key,
    pub(crate) extractor: Key,
    pub(crate) expiry_ms: u64,
}
pub(crate) struct Filter {
    pub(crate) scope: Key,
    pub(crate) path: Key,
    pub(crate) class: Key,
}
pub(crate) struct Query {
    pub(crate) text: String,
    pub(crate) filter: Filter,
    pub(crate) limit: u64,
    pub(crate) cursor: Option<Key>,
}
pub(crate) struct Manifest {
    pub(crate) version: u16,
    pub(crate) scope: Key,
    pub(crate) revision: Key,
    pub(crate) generation: u64,
    pub(crate) analyzer: Key,
    pub(crate) artifacts: Vec<Key>,
}
pub(crate) struct Token {
    pub(crate) normalized: String,
    pub(crate) span: Span,
}
pub(crate) struct Posting {
    pub(crate) source: Key,
    pub(crate) term: Key,
    pub(crate) positions: Vec<Span>,
}
pub(crate) struct Vector {
    pub(crate) model: Key,
    pub(crate) tokenizer: Key,
    pub(crate) source: Key,
    pub(crate) values: Vec<f32>,
}
pub(crate) struct Hit {
    pub(crate) source: Key,
    pub(crate) span: Span,
    pub(crate) score: f64,
    pub(crate) symbol: Option<Key>,
}
pub(crate) struct Page {
    pub(crate) query: Key,
    pub(crate) scope: Key,
    pub(crate) generation: u64,
    pub(crate) hits: Vec<Hit>,
    pub(crate) partial: bool,
    pub(crate) degraded: bool,
    pub(crate) cursor: Option<Key>,
}
```

Each planned module defines its own crate-private Decision trait. Methods borrow one exclusive adapter with the authenticated principal, policy epoch, purpose, lease, snapshot, clock and required service handles injected by composition. Bind an immutable snapshot and authorization decision per call. Use the first-party edges above exclusively. Return owned values. No borrowed input survives the call. Helpers operate on already authorized values. The adapter checks live scope before any presence test and again before release or commit.

Reject denial first, then cancellation or deadline expiry, stale pins, invalid data and finally depleted work allowance. Check raw length before decoding. Use the minimum of approved profile, provider and operation limits. Charge input bytes, scratch, counts, iterations and returned allocations before use. Missing bounds disable the operation. Check arithmetic and refuse overflow as Capacity. No unbounded retry or implicit remote fallback. Log only safe class codes and authorized counts.

Read decisions leave no durable state. Poll cancellation between batches. Discard scratch and release leases on all exits. Writers stage without holding locks across provider calls, then compare revision and authorization epoch under one scoped writer fence. Commit root and request receipt together. Cancellation before commitment releases provisional reservations. After commitment recover by the original identity and input digest. On uncertain status return UnknownOutcome and reconcile before replay. Never reuse a receipt for different input. Never restore expired or withdrawn visibility.

Each module includes an isolated Rust test of a local decision. Copy its Rust fence to a temporary case.rs and run `rustc --edition 2021 --test -Dwarnings case.rs -o case && ./case`. The complete scenario still requires the owning implementation, including real storage and service fault injection where applicable.

- [`lib.rs`](specifications/modules/lib.md)
- [`error.rs`](specifications/modules/error.md)
- [`query.rs`](specifications/modules/query.md)
- [`index.rs`](specifications/modules/index.md)
- [`document.rs`](specifications/modules/document.md)
- [`ingestion.rs`](specifications/modules/ingestion.md)
- [`lexical/mod.rs`](specifications/modules/lexical/mod.md)
- [`lexical/tokenizer.rs`](specifications/modules/lexical/tokenizer.md)
- [`lexical/inverted_index.rs`](specifications/modules/lexical/inverted_index.md)
- [`lexical/ranking.rs`](specifications/modules/lexical/ranking.md)
- [`semantic/mod.rs`](specifications/modules/semantic/mod.md)
- [`semantic/embeddings.rs`](specifications/modules/semantic/embeddings.md)
- [`semantic/vector.rs`](specifications/modules/semantic/vector.md)
- [`semantic/similarity.rs`](specifications/modules/semantic/similarity.md)
- [`semantic/index.rs`](specifications/modules/semantic/index.md)
- [`hybrid/mod.rs`](specifications/modules/hybrid/mod.md)
- [`hybrid/fusion.rs`](specifications/modules/hybrid/fusion.md)
- [`hybrid/reranking.rs`](specifications/modules/hybrid/reranking.md)
- [`code_search.rs`](specifications/modules/code_search.md)
- [`filters.rs`](specifications/modules/filters.md)
- [`incremental.rs`](specifications/modules/incremental.md)
- [`persistence.rs`](specifications/modules/persistence.md)
