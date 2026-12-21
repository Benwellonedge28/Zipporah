# Research crate design

**Contract version** 1.0. Master design §37. Planned implementation.

## Responsibility and dependencies

Select reviewed local or approved external route, store timestamp and bibliographic metadata, extract claim with pinpoint evidence and label corroboration or uncertainty.

First-party dependencies: [foundation](../foundation/DESIGN.md), [networking](../networking/DESIGN.md), [storage](../storage/DESIGN.md), [security](../security/DESIGN.md)

- [Architecture and component boundaries](../../specifications/0100-architecture/component-boundaries.md)

## API and data

The operation names below define the crate boundary. Put typed requests, results and record definitions in the modules shown under Source layout. The caller supplies validated identifiers and a deadline where execution can block. Return a typed result. Accept cancellation for long operations and preserve an outcome when cancellation arrives after a durable commit.

- `query(scope)`
- `fetch_source(uri)`
- `extract_claims(source)`
- `assemble_report()`

Record families: SourceRecord, retrieval time, content digest, citation and claim classification. Encode durable records versioned at the storage boundary. Use immutable digest references for payloads and revision-checked writes for mutable state. Bare integers crossing a boundary must have explicit units.

### Primary typed interface

The following contract uses Rust-shaped signatures. Names such as `Result<T>` refer to this crate's typed error result, and adapter-specific handles remain opaque to callers.

- `SourceRecord { source_id, uri, retrieved_at, digest, title, publisher, access_scope }`
- `Claim { text, source_ref, pinpoint, status }`

- `fetch_source(request: SourceRequest, grant: GrantRef) -> Result<SourceRecord>`

## Failure, safety and resource limits

No network in offline mode. Limit URL schemes, hosts, redirects, byte count and excerpt duplication. Protect private query content.

- `Offline`
- `SourceUnavailable`
- `IntegrityMismatch`
- `ScopeDenied`

Report the specific limiting field or missing capability and preserve safe status/evidence. A transient failure is retryable only at a documented idempotent boundary. Revalidate permissions before retries and reconcile uncertain effects before repeating writes.

## Source layout

Keep the master specification's module ownership and move a module only with an approved boundary change.

```text
crates/research/src/
├── lib.rs
├── error.rs
├── question.rs
├── plan.rs
├── source.rs
├── discovery.rs
├── retrieval.rs
├── extraction.rs
├── credibility.rs
├── comparison.rs
├── synthesis.rs
├── citation.rs
├── provenance.rs
├── cache.rs
├── offline_library.rs
├── providers/
│   ├── mod.rs
│   ├── web.rs
│   ├── documentation.rs
│   ├── repository.rs
│   ├── academic.rs
│   └── local.rs
└── reporting.rs
```

## Implementation and acceptance

Implement value types and validation first. Wire the successful path through its typed interface and dependency ports. Add failure and cancellation handling before promoting the feature. Then verify this crate's contract with deterministic and negative fixtures.

Test dead source, conflicting citations and forbidden destination.

## Planned source-file contracts

The entries below specify file ownership, required behavior and test cases. The internal decision interfaces are candidates for review.

- [`lib.rs`](specifications/modules/lib.md)
- [`error.rs`](specifications/modules/error.md)
- [`question.rs`](specifications/modules/question.md)
- [`plan.rs`](specifications/modules/plan.md)
- [`source.rs`](specifications/modules/source.md)
- [`discovery.rs`](specifications/modules/discovery.md)
- [`retrieval.rs`](specifications/modules/retrieval.md)
- [`extraction.rs`](specifications/modules/extraction.md)
- [`credibility.rs`](specifications/modules/credibility.md)
- [`comparison.rs`](specifications/modules/comparison.md)
- [`synthesis.rs`](specifications/modules/synthesis.md)
- [`citation.rs`](specifications/modules/citation.md)
- [`provenance.rs`](specifications/modules/provenance.md)
- [`cache.rs`](specifications/modules/cache.md)
- [`offline_library.rs`](specifications/modules/offline_library.md)
- [`providers/mod.rs`](specifications/modules/providers/mod.md)
- [`providers/web.rs`](specifications/modules/providers/web.md)
- [`providers/documentation.rs`](specifications/modules/providers/documentation.md)
- [`providers/repository.rs`](specifications/modules/providers/repository.md)
- [`providers/academic.rs`](specifications/modules/providers/academic.md)
- [`providers/local.rs`](specifications/modules/providers/local.md)
- [`reporting.rs`](specifications/modules/reporting.md)

## Internal decision interfaces

Each crate-private method takes an immutable receiver bound by the caller to one authenticated principal, workspace, capability set, policy revision, record revision, monotonic deadline and cancellation signal. Keys are immutable SHA-256 content references to versioned scoped records or their canonical identifiers. A key carries no authority. Verified flags and observed counts come only from the declared dependency adapters under that snapshot. Never decode them as client assertions. Borrowed slices live only through the call. Returned values are owned.

Resolve the active profile and tighter backend bounds before admission. Reject missing bounds, excessive bytes, count, depth or work as Limit. Validate scope before revealing state. Check cancellation and deadline at entry, each bounded iteration and before handoff. Never wrap counters. Charge scans including nested comparisons against remaining work. Reject malformed inputs as Invalid unless a more specific error is given. Use stable key order for ties. Hold no lock during external calls. Stage results privately and release temporary charges on all exits. The caller rechecks the epoch and original revision before publishing. Discard stale decisions and reconcile ambiguous submissions by pinned identity before retry. Record only the test ID, outcome and scoped evidence reference in ordinary diagnostics.

These decisions have no independent persistence or wire format. Owning adapters enforce version checks and durable transitions. Tests use synthetic values and reduced key representations to exercise one predicate per file. Run the extracted Rust fence with `rustc --edition 2021 --test case.rs -o case-tests && ./case-tests`. Exercise the complete fixture in the integrated owner before acceptance. Independent review, adapter qualification and measured resource limits remain open.

The following types live at the crate root. Each module imports the subset it uses.


    pub type Key = [u8; 32];
    pub enum Fault { Invalid, ScopeDenied, Stale, Conflict, Limit, Cancelled, Unsupported, Offline, SourceUnavailable, IntegrityMismatch }
    pub enum Finding { Unknown, Conflict, Claimed, Inferred, Observed }
