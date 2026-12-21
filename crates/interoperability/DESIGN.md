# Interoperability crate design

**Contract version** 1.0. Master design §50. Planned implementation.

## Responsibility and dependencies

Negotiate versions, validate size and required fields, normalize into internal DTOs, route through gateway, translate errors without exposing internals.

First-party dependencies: [foundation](../foundation/DESIGN.md), [networking](../networking/DESIGN.md), [providers](../providers/DESIGN.md)

- [Interoperability](../../specifications/2800-interoperability/interoperability.md)
- [Applications](../../specifications/3000-applications/applications.md)

## API and data

The operation names below define the crate boundary. Put typed requests, results and record definitions in the modules shown under Source layout. The caller supplies validated identifiers and a deadline where execution can block. Return a typed result. Accept cancellation for long operations and preserve an outcome when cancellation arrives after a durable commit.

- `negotiate(protocol)`
- `decode(envelope)`
- `translate(request)`
- `encode(response)`

Record families: Versioned protocol envelope, capability descriptor, structured error and mapping receipt. Encode durable records versioned at the storage boundary. Use immutable digest references for payloads and revision-checked writes for mutable state. Bare integers crossing a boundary must have explicit units.

### Primary typed interface

The following contract uses Rust-shaped signatures. Names such as `Result<T>` refer to this crate's typed error result, and adapter-specific handles remain opaque to callers.

- `ProtocolEnvelope { version, request_id, operation, workspace, payload }`
- `ProtocolError { code, request_id, retryable, safe_details }`

- `translate(request: ProtocolEnvelope, session: NegotiatedProtocol) -> Result<GatewayRequest>`

## Failure, safety and resource limits

Reject unknown majors or ambiguous capabilities. No cross-protocol privilege expansion. ULABI is optional and unadvertised until verified.

- `UnsupportedVersion`
- `InvalidEnvelope`
- `FeatureUnavailable`

Report the specific limiting field or missing capability and preserve safe status/evidence. A transient failure is retryable only at a documented idempotent boundary. Revalidate permissions before retries and reconcile uncertain effects before repeating writes.

## Source layout

Keep the master specification's module ownership and move a module only with an approved boundary change.

```text
crates/interoperability/src/
├── lib.rs
├── error.rs
├── protocol.rs
├── negotiation.rs
├── compatibility.rs
├── serialization.rs
├── json_rpc/
├── mcp/
│   ├── mod.rs
│   ├── client.rs
│   ├── server.rs
│   ├── transport.rs
│   ├── tools.rs
│   ├── resources.rs
│   └── security.rs
├── lsp/
├── dap/
├── rest/
├── grpc/
├── openapi/
└── ulabi/
```

## Implementation and acceptance

Implement value types and validation first. Wire the successful path through its typed interface and dependency ports. Add failure and cancellation handling before promoting the feature. Then verify this crate's contract with deterministic and negative fixtures.

Golden fixtures for version negotiation and oversized input rejection.

## Planned source-file contracts

The entries below specify file ownership, required behavior and test cases. These proposed decision contracts require independent semantic review and live adapter qualification.

- [`lib.rs`](specifications/modules/lib.md)
- [`error.rs`](specifications/modules/error.md)
- [`protocol.rs`](specifications/modules/protocol.md)
- [`negotiation.rs`](specifications/modules/negotiation.md)
- [`compatibility.rs`](specifications/modules/compatibility.md)
- [`serialization.rs`](specifications/modules/serialization.md)
- [`mcp/mod.rs`](specifications/modules/mcp/mod.md)
- [`mcp/client.rs`](specifications/modules/mcp/client.md)
- [`mcp/server.rs`](specifications/modules/mcp/server.md)
- [`mcp/transport.rs`](specifications/modules/mcp/transport.md)
- [`mcp/tools.rs`](specifications/modules/mcp/tools.md)
- [`mcp/resources.rs`](specifications/modules/mcp/resources.md)
- [`mcp/security.rs`](specifications/modules/mcp/security.md)

## Proposed decision interfaces

A session binds authenticated peer, actor, protocol version, workspace, capability snapshot and negotiated frame limits. Frame before decoding. Reject unknown required fields and ambiguous mappings. Translate operations without changing their authority or units, then route through the injected application gateway. Never treat protocol success as an effect receipt. Keep ULABI disabled and unadvertised pending qualification. Transport errors and operation errors remain distinct.

Each file defines a crate-private decision port behind the primary API. The composition root supplies an authenticated adapter with a pinned workspace, purpose, caller, policy revision, cancellation source and finite resource lease. The exclusive receiver serializes local adapter calls. Stateless checks retain no input after return. Shared mutations require an owner transaction or compare-and-swap even across different adapter instances. Never hold a local lock while calling another service.

The local Id alias denotes a nonzero 16-byte identifier in network order validated for its named role. Hash is a 32-byte SHA-256 digest referencing verified immutable bytes. IDs and digests alone confer no privileges. Inputs such as eligibility flags, times and balances come from trusted adapters under the same revision. Byte counts are unsigned octets, timestamps are local monotonic milliseconds and capability sets are unsigned bit masks with unknown required bits rejected. Slices and strings are borrowed only for the call. Copy retained values under a separate reservation. Return owned values. These are in-process projections, with no direct serialization or new database schema.

Reject unsupported controls and missing limits before allocating. Apply the tightest profile, operation and backend bounds on bytes, items and duration. Check authentication before exposing state, then validate bindings and freshness before spending quota. Use checked arithmetic and return Limit on overflow. Cancellation before effects releases unspent reservations. Recheck authority and deadline at dispatch. After a possible effect, preserve the intent and report Unknown until authoritative reconciliation. Committed outcomes survive cancellation. Log only safe error code, correlation ID and revision. Retry only proven safe operations within the original deadline and attempt limit.

For each file compile the Rust block as an isolated test crate with rustc --edition 2021 --test -Dwarnings and run the resulting binary. The executable predicate checks one local invariant. The accompanying scenario additionally requires a synthetic service fixture with call counts, observed revision and redacted evidence. Adapter implementation, persistence and transport qualification where relevant, limit calibration and independent review remain open.
