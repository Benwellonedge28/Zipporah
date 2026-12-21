# Synchronization crate design

**Contract version** 1.0. Master design §47. Planned implementation.

## Responsibility and dependencies

Authenticate counterpart, compare manifest inventory, stage verified chunks, apply causally ordered versioned changes, preserve competing writes for resolution.

First-party dependencies: [foundation](../foundation/DESIGN.md), [networking](../networking/DESIGN.md), [storage](../storage/DESIGN.md), [audit](../audit/DESIGN.md)

- [Networking](../../specifications/2600-networking/networking.md)
- [Distributed](../../specifications/2700-distributed/distributed.md)

## API and data

The operation names below define the crate boundary. Put typed requests, results and record definitions in the modules shown under Source layout. The caller supplies validated identifiers and a deadline where execution can block. Return a typed result. Accept cancellation for long operations and preserve an outcome when cancellation arrives after a durable commit.

- `offer_manifest(scope)`
- `pull(cursor)`
- `apply(delta)`
- `reconcile()`

Record families: ReplicaId, sequence cursor, artifact digest, conflict record and receipt. Encode durable records versioned at the storage boundary. Use immutable digest references for payloads and revision-checked writes for mutable state. Bare integers crossing a boundary must have explicit units.

### Primary typed interface

The following contract uses Rust-shaped signatures. Names such as `Result<T>` refer to this crate's typed error result, and adapter-specific handles remain opaque to callers.

- `DeltaManifest { replica_id, scope, schema, base_cursor, end_cursor, objects, digest }`
- `ApplyReceipt { cursor, accepted_changes, conflicts }`

- `apply(delta: VerifiedDelta, target: ReplicaScope) -> Result<ApplyReceipt>`

## Failure, safety and resource limits

Bound batch bytes and artifact size. Unknown schema quarantined. Resume from last applied cursor and dedupe repeated chunks.

- `ReplicaDenied`
- `Conflict`
- `IntegrityMismatch`
- `UnsupportedSchema`

Report the specific limiting field or missing capability and preserve safe status/evidence. A transient failure is retryable only at a documented idempotent boundary. Revalidate permissions before retries and reconcile uncertain effects before repeating writes.

## Source layout

Keep the master specification's module ownership and move a module only with an approved boundary change.

```text
crates/synchronization/src/
├── lib.rs
├── error.rs
├── synchronization.rs
├── manifest.rs
├── change_set.rs
├── version.rs
├── conflict.rs
├── reconciliation.rs
├── replication.rs
├── compression.rs
├── encryption.rs
├── integrity.rs
├── checkpoint.rs
├── offline_queue.rs
└── transport.rs
```

## Implementation and acceptance

Implement value types and validation first. Wire the successful path through its typed interface and dependency ports. Add failure and cancellation handling before promoting the feature. Then verify this crate's contract with deterministic and negative fixtures.

Drop connection mid-transfer, resume, preserve divergent histories.

## Planned source-file contracts

The entries below specify file ownership, required behavior and test cases. These proposed decision contracts require independent semantic review and live adapter qualification.

- [`lib.rs`](specifications/modules/lib.md)
- [`error.rs`](specifications/modules/error.md)
- [`synchronization.rs`](specifications/modules/synchronization.md)
- [`manifest.rs`](specifications/modules/manifest.md)
- [`change_set.rs`](specifications/modules/change_set.md)
- [`version.rs`](specifications/modules/version.md)
- [`conflict.rs`](specifications/modules/conflict.md)
- [`reconciliation.rs`](specifications/modules/reconciliation.md)
- [`replication.rs`](specifications/modules/replication.md)
- [`compression.rs`](specifications/modules/compression.md)
- [`encryption.rs`](specifications/modules/encryption.md)
- [`integrity.rs`](specifications/modules/integrity.md)
- [`checkpoint.rs`](specifications/modules/checkpoint.md)
- [`offline_queue.rs`](specifications/modules/offline_queue.md)
- [`transport.rs`](specifications/modules/transport.md)

## Proposed decision interfaces

A replica cursor belongs to one authenticated source, target, scope and generation. Scope authorization precedes inventory disclosure. Validate manifest, lengths and chunk digests before staging. Complete object verification precedes the storage transaction that binds changes, unresolved variants, cursor and replay receipt. A gap, stale base or partial transfer cannot advance applied state. Acknowledge only committed deltas and retain conflict provenance for audit.

Each file defines a crate-private decision port behind the primary API. The composition root supplies an authenticated adapter with a pinned workspace, purpose, caller, policy revision, cancellation source and finite resource lease. The exclusive receiver serializes local adapter calls. Stateless checks retain no input after return. Shared mutations require an owner transaction or compare-and-swap even across different adapter instances. Never hold a local lock while calling another service.

The local Id alias denotes a nonzero 16-byte identifier in network order validated for its named role. Hash is a 32-byte SHA-256 digest referencing verified immutable bytes. IDs and digests alone confer no privileges. Inputs such as eligibility flags, times and balances come from trusted adapters under the same revision. Byte counts are unsigned octets, timestamps are local monotonic milliseconds and capability sets are unsigned bit masks with unknown required bits rejected. Slices and strings are borrowed only for the call. Copy retained values under a separate reservation. Return owned values. These are in-process projections, with no direct serialization or new database schema.

Reject unsupported controls and missing limits before allocating. Apply the tightest profile, operation and backend bounds on bytes, items and duration. Check authentication before exposing state, then validate bindings and freshness before spending quota. Use checked arithmetic and return Limit on overflow. Cancellation before effects releases unspent reservations. Recheck authority and deadline at dispatch. After a possible effect, preserve the intent and report Unknown until authoritative reconciliation. Committed outcomes survive cancellation. Log only safe error code, correlation ID and revision. Retry only proven safe operations within the original deadline and attempt limit.

For each file compile the Rust block as an isolated test crate with rustc --edition 2021 --test -Dwarnings and run the resulting binary. The executable predicate checks one local invariant. The accompanying scenario additionally requires a synthetic service fixture with call counts, observed revision and redacted evidence. Adapter implementation, persistence and transport qualification where relevant, limit calibration and independent review remain open.
