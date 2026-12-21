# Context crate design

**Contract version** 1.0. Master design §21. Planned implementation.

## Responsibility and dependencies

Load pinned requirements and applicable instructions, then mandatory evidence, then rank eligible snippets. Dedupe by digest and admit within provider-measured tokens. Preserve origin and trust tags.

First-party dependencies: [foundation](../foundation/DESIGN.md), [repository](../repository/DESIGN.md), [search](../search/DESIGN.md), [security](../security/DESIGN.md)

- [Context](../../specifications/0700-context/context.md)

## API and data

The operation names below define the crate boundary. Put typed requests, results and record definitions in the modules shown under Source layout. The caller supplies validated identifiers and a deadline where execution can block. Return a typed result. Accept cancellation for long operations and preserve an outcome when cancellation arrives after a durable commit.

- `assemble(request, snapshot, budget)`
- `explain(selection)`

Record families: ContextItem with source revision, span, trust, token count and digest. Encode durable records versioned at the storage boundary. Use immutable digest references for payloads and revision-checked writes for mutable state. Bare integers crossing a boundary must have explicit units.

### Primary typed interface

The following contract uses Rust-shaped signatures. Names such as `Result<T>` refer to this crate's typed error result, and adapter-specific handles remain opaque to callers.

- `ContextItem { source_revision, source_path, byte_span, digest, trust_class, sensitivity, token_count }`
- `ContextBundle { items, tokenizer_digest, omissions }`

- `assemble(request: ContextRequest, snapshot: SnapshotRef, budget: TokenBudget) -> Result<ContextBundle>`

## Failure, safety and resource limits

Never silently truncate mandatory policy. Exclude secret-bearing content and out-of-scope items. Record omission counts without content.

- `MandatoryContextTooLarge`
- `ScopeDenied`
- `TokenizerUnavailable`

Report the specific limiting field or missing capability and preserve safe status/evidence. A transient failure is retryable only at a documented idempotent boundary. Revalidate permissions before retries and reconcile uncertain effects before repeating writes.

## Source layout

Keep the master specification's module ownership and move a module only with an approved boundary change.

```text
crates/context/src/
├── lib.rs
├── error.rs
├── context.rs
├── builder.rs
├── window.rs
├── token_budget.rs
├── prioritization.rs
├── relevance.rs
├── compression.rs
├── summarization.rs
├── truncation.rs
├── retrieval.rs
├── deduplication.rs
├── provenance.rs
├── prompt.rs
├── template.rs
├── isolation.rs
└── cache.rs
```

## Implementation and acceptance

Implement value types and validation first. Wire the successful path through its typed interface and dependency ports. Add failure and cancellation handling before promoting the feature. Then verify this crate's contract with deterministic and negative fixtures.

Test prompt-like repository text, stable rank ties, token hard ceiling and no cross-scope retrieval.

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
pub(crate) struct Binding {
    pub(crate) actor: Key,
    pub(crate) workspace: Key,
    pub(crate) assignment: Key,
    pub(crate) snapshot: Key,
    pub(crate) policy: Key,
    pub(crate) epoch: u64,
    pub(crate) template: Key,
    pub(crate) tokenizer: Key,
    pub(crate) destination: Key,
}
pub(crate) type Tokens = u64;
pub(crate) struct Item {
    pub(crate) source: Key,
    pub(crate) span: Span,
    pub(crate) digest: Key,
    pub(crate) class: Key,
    pub(crate) trust: Key,
    pub(crate) evidence: Vec<Key>,
    pub(crate) tokens: Tokens,
    pub(crate) required: bool,
    pub(crate) score: i64,
}
pub(crate) struct Omission {
    pub(crate) reason: Code,
    pub(crate) count: u64,
}
pub(crate) struct Bundle {
    pub(crate) version: u16,
    pub(crate) binding: Binding,
    pub(crate) items: Vec<Item>,
    pub(crate) omissions: Vec<Omission>,
    pub(crate) digest: Key,
}
pub(crate) struct Message {
    pub(crate) policy: bool,
    pub(crate) data: Vec<u8>,
}
pub(crate) struct Rank {
    pub(crate) source: Key,
    pub(crate) score: i64,
}
```

Each planned module defines its own crate-private Decision trait. Methods borrow one exclusive adapter with the authenticated principal, policy epoch, purpose, lease, snapshot, clock and required service handles injected by composition. Bind an immutable snapshot and authorization decision per call. Use the first-party edges above exclusively. Return owned values. No borrowed input survives the call. Helpers operate on already authorized values. The adapter checks live scope before any presence test and again before release or commit.

Reject denial first, then cancellation or deadline expiry, stale pins, invalid data and finally depleted work allowance. Check raw length before decoding. Use the minimum of approved profile, provider and operation limits. Charge input bytes, scratch, counts, iterations and returned allocations before use. Missing bounds disable the operation. Check arithmetic and refuse overflow as Capacity. No unbounded retry or implicit remote fallback. Log only safe class codes and authorized counts.

Read decisions leave no durable state. Poll cancellation between batches. Discard scratch and release leases on all exits. Writers stage without holding locks across provider calls, then compare revision and authorization epoch under one scoped writer fence. Commit root and request receipt together. Cancellation before commitment releases provisional reservations. After commitment recover by the original identity and input digest. On uncertain status return UnknownOutcome and reconcile before replay. Never reuse a receipt for different input. Never restore expired or withdrawn visibility.

Each module includes an isolated Rust test of a local decision. Copy its Rust fence to a temporary case.rs and run `rustc --edition 2021 --test -Dwarnings case.rs -o case && ./case`. The complete scenario still requires the owning implementation, including real storage and service fault injection where applicable.

- [`lib.rs`](specifications/modules/lib.md)
- [`error.rs`](specifications/modules/error.md)
- [`context.rs`](specifications/modules/context.md)
- [`builder.rs`](specifications/modules/builder.md)
- [`window.rs`](specifications/modules/window.md)
- [`token_budget.rs`](specifications/modules/token_budget.md)
- [`prioritization.rs`](specifications/modules/prioritization.md)
- [`relevance.rs`](specifications/modules/relevance.md)
- [`compression.rs`](specifications/modules/compression.md)
- [`summarization.rs`](specifications/modules/summarization.md)
- [`truncation.rs`](specifications/modules/truncation.md)
- [`retrieval.rs`](specifications/modules/retrieval.md)
- [`deduplication.rs`](specifications/modules/deduplication.md)
- [`provenance.rs`](specifications/modules/provenance.md)
- [`prompt.rs`](specifications/modules/prompt.md)
- [`template.rs`](specifications/modules/template.md)
- [`isolation.rs`](specifications/modules/isolation.md)
- [`cache.rs`](specifications/modules/cache.md)
