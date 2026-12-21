# Knowledge crate design

**Contract version** 1.0. Master design §24. Planned implementation.

## Responsibility and dependencies

Canonicalize source identity, stage graph for one revision, atomically switch active pointer and filter edges through authorized nodes. Retract invalidated contributions.

First-party dependencies: [foundation](../foundation/DESIGN.md), [storage](../storage/DESIGN.md), [source-analysis](../source-analysis/DESIGN.md)

- [Knowledge](../../specifications/0900-knowledge/knowledge.md)

## API and data

The operation names below define the crate boundary. Put typed requests, results and record definitions in the modules shown under Source layout. The caller supplies validated identifiers and a deadline where execution can block. Return a typed result. Accept cancellation for long operations and preserve an outcome when cancellation arrives after a durable commit.

- `upsert_revision(graph)`
- `query(scope, revision, pattern)`
- `retract(source)`

Record families: Typed nodes, edges, provenance and revision journal. Encode durable records versioned at the storage boundary. Use immutable digest references for payloads and revision-checked writes for mutable state. Bare integers crossing a boundary must have explicit units.

### Primary typed interface

The following contract uses Rust-shaped signatures. Names such as `Result<T>` refer to this crate's typed error result, and adapter-specific handles remain opaque to callers.

- `GraphNode { id, entity_kind, revision, source_refs, confidence }`
- `GraphEdge { from, to, relation, evidence_ref }`
- `GraphRevision { id, source_snapshot }`

- `upsert_revision(graph: GraphRevisionDraft) -> Result<GraphRevision>`

## Failure, safety and resource limits

Stop traversal at the resolved `knowledge.max_traversal_depth` and `knowledge.max_results` or the admitted execution budget, whichever is exhausted first. Unknown edges remain uncertain, with provenance.

- `InvalidRelation`
- `RevisionConflict`
- `QueryLimit`

Report the specific limiting field or missing capability and preserve safe status/evidence. A transient failure is retryable only at a documented idempotent boundary. Revalidate permissions before retries and reconcile uncertain effects before repeating writes.

## Source layout

Keep the master specification's module ownership and move a module only with an approved boundary change.

```text
crates/knowledge/src/
├── lib.rs
├── error.rs
├── entity.rs
├── relationship.rs
├── graph.rs
├── ontology.rs
├── schema.rs
├── extraction.rs
├── ingestion.rs
├── validation.rs
├── inference.rs
├── query.rs
├── traversal.rs
├── provenance.rs
├── versioning.rs
├── conflict.rs
├── domains/
│   ├── mod.rs
│   ├── software.rs
│   ├── architecture.rs
│   ├── dependencies.rs
│   ├── documentation.rs
│   └── organizational.rs
└── persistence.rs
```

## Implementation and acceptance

Implement value types and validation first. Wire the successful path through its typed interface and dependency ports. Add failure and cancellation handling before promoting the feature. Then verify this crate's contract with deterministic and negative fixtures.

Reindex changed files, prove stale edges disappear and graph traversal cannot leak private nodes.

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
pub(crate) enum Domain {
    Software,
    Architecture,
    Dependencies,
    Documentation,
    Organizational,
    Opaque,
}
pub(crate) enum Status {
    Observed,
    Candidate,
    Derived,
    Disputed,
}
pub(crate) struct Node {
    pub(crate) id: Key,
    pub(crate) domain: Domain,
    pub(crate) kind: Key,
    pub(crate) source: Key,
}
pub(crate) struct Evidence {
    pub(crate) source: Key,
    pub(crate) revision: Key,
    pub(crate) bytes: Span,
    pub(crate) digest: Key,
    pub(crate) rule: Key,
    pub(crate) confidence_ppm: u32,
}
pub(crate) struct Edge {
    pub(crate) from: Key,
    pub(crate) to: Key,
    pub(crate) kind: Key,
    pub(crate) evidence: Vec<Evidence>,
    pub(crate) status: Status,
}
pub(crate) struct Fact {
    pub(crate) id: Key,
    pub(crate) edge: Edge,
    pub(crate) premises: Vec<Key>,
}
pub(crate) struct Snapshot {
    pub(crate) generation: u64,
    pub(crate) ontology: Key,
    pub(crate) source: Key,
    pub(crate) nodes: Vec<Node>,
    pub(crate) facts: Vec<Fact>,
}
pub(crate) struct Page {
    pub(crate) results: Vec<Key>,
    pub(crate) cursor: Option<Key>,
    pub(crate) partial: bool,
}
```

Each planned module defines its own crate-private Decision trait. Methods borrow one exclusive adapter with the authenticated principal, policy epoch, purpose, lease, snapshot, clock and required service handles injected by composition. Bind an immutable snapshot and authorization decision per call. Use the first-party edges above exclusively. Return owned values. No borrowed input survives the call. Helpers operate on already authorized values. The adapter checks live scope before any presence test and again before release or commit.

Reject denial first, then cancellation or deadline expiry, stale pins, invalid data and finally depleted work allowance. Check raw length before decoding. Use the minimum of approved profile, provider and operation limits. Charge input bytes, scratch, counts, iterations and returned allocations before use. Missing bounds disable the operation. Check arithmetic and refuse overflow as Capacity. No unbounded retry or implicit remote fallback. Log only safe class codes and authorized counts.

Read decisions leave no durable state. Poll cancellation between batches. Discard scratch and release leases on all exits. Writers stage without holding locks across provider calls, then compare revision and authorization epoch under one scoped writer fence. Commit root and request receipt together. Cancellation before commitment releases provisional reservations. After commitment recover by the original identity and input digest. On uncertain status return UnknownOutcome and reconcile before replay. Never reuse a receipt for different input. Never restore expired or withdrawn visibility.

Each module includes an isolated Rust test of a local decision. Copy its Rust fence to a temporary case.rs and run `rustc --edition 2021 --test -Dwarnings case.rs -o case && ./case`. The complete scenario still requires the owning implementation, including real storage and service fault injection where applicable.

- [`lib.rs`](specifications/modules/lib.md)
- [`error.rs`](specifications/modules/error.md)
- [`entity.rs`](specifications/modules/entity.md)
- [`relationship.rs`](specifications/modules/relationship.md)
- [`graph.rs`](specifications/modules/graph.md)
- [`ontology.rs`](specifications/modules/ontology.md)
- [`schema.rs`](specifications/modules/schema.md)
- [`extraction.rs`](specifications/modules/extraction.md)
- [`ingestion.rs`](specifications/modules/ingestion.md)
- [`validation.rs`](specifications/modules/validation.md)
- [`inference.rs`](specifications/modules/inference.md)
- [`query.rs`](specifications/modules/query.md)
- [`traversal.rs`](specifications/modules/traversal.md)
- [`provenance.rs`](specifications/modules/provenance.md)
- [`versioning.rs`](specifications/modules/versioning.md)
- [`conflict.rs`](specifications/modules/conflict.md)
- [`domains/mod.rs`](specifications/modules/domains/mod.md)
- [`domains/software.rs`](specifications/modules/domains/software.md)
- [`domains/architecture.rs`](specifications/modules/domains/architecture.md)
- [`domains/dependencies.rs`](specifications/modules/domains/dependencies.md)
- [`domains/documentation.rs`](specifications/modules/domains/documentation.md)
- [`domains/organizational.rs`](specifications/modules/domains/organizational.md)
- [`persistence.rs`](specifications/modules/persistence.md)
