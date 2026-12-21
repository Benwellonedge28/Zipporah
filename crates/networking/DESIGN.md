# Networking crate design

**Contract version** 1.0. Master design §46. Planned implementation.

## Responsibility and dependencies

Validate scheme and destination before and after resolution and redirects, enforce allowed addresses and TLS identity, cap headers/body and capture remote outcome.

First-party dependencies: [foundation](../foundation/DESIGN.md), [governance](../governance/DESIGN.md), [security](../security/DESIGN.md), [resources](../resources/DESIGN.md)

- [Networking](../../specifications/2600-networking/networking.md)

## API and data

The operation names below define the crate boundary. Put typed requests, results and record definitions in the modules shown under Source layout. The caller supplies validated identifiers and a deadline where execution can block. Return a typed result. Accept cancellation for long operations and preserve an outcome when cancellation arrives after a durable commit.

- `resolve_approved(destination)`
- `request(request)`
- `stream(endpoint)`

Record families: EndpointIdentity, normalized destination, policy, timeout and receipt. Encode durable records versioned at the storage boundary. Use immutable digest references for payloads and revision-checked writes for mutable state. Bare integers crossing a boundary must have explicit units.

### Primary typed interface

The following contract uses Rust-shaped signatures. Names such as `Result<T>` refer to this crate's typed error result, and adapter-specific handles remain opaque to callers.

- `NetworkRequest { destination, method, purpose, sensitivity, deadline_ms, max_response_bytes, credential_ref? }`
- `NetworkReceipt { status, approved_origin, body_ref, trace_id }`

- `request(request: NetworkRequest, policy: NetworkDecision, cancel: Cancellation) -> Result<NetworkReceipt>`

## Failure, safety and resource limits

Default deny in offline profiles. No implicit proxy or credential forwarding across origins. Set the effective deadline using `networking.request_deadline_ms` and the remaining operation deadline.

- `NetworkDenied`
- `EndpointChanged`
- `TlsFailure`
- `Timeout`

Report the specific limiting field or missing capability and preserve safe status/evidence. A transient failure is retryable only at a documented idempotent boundary. Revalidate permissions before retries and reconcile uncertain effects before repeating writes.

## Source layout

Keep the master specification's module ownership and move a module only with an approved boundary change.

```text
crates/networking/src/
├── lib.rs
├── error.rs
├── transport.rs
├── connection.rs
├── endpoint.rs
├── discovery.rs
├── authentication.rs
├── tls.rs
├── http.rs
├── websocket.rs
├── quic.rs
├── retry.rs
├── timeout.rs
├── rate_limit.rs
├── bandwidth.rs
├── proxy.rs
├── offline.rs
└── policy.rs
```

## Implementation and acceptance

Implement value types and validation first. Wire the successful path through its typed interface and dependency ports. Add failure and cancellation handling before promoting the feature. Then verify this crate's contract with deterministic and negative fixtures.

Test redirect to denied destination, offline no DNS and truncated body handling.

## Planned source-file contracts

The entries below specify file ownership, required behavior and test cases. These proposed decision contracts require independent semantic review and live adapter qualification.

- [`lib.rs`](specifications/modules/lib.md)
- [`error.rs`](specifications/modules/error.md)
- [`transport.rs`](specifications/modules/transport.md)
- [`connection.rs`](specifications/modules/connection.md)
- [`endpoint.rs`](specifications/modules/endpoint.md)
- [`discovery.rs`](specifications/modules/discovery.md)
- [`authentication.rs`](specifications/modules/authentication.md)
- [`tls.rs`](specifications/modules/tls.md)
- [`http.rs`](specifications/modules/http.md)
- [`websocket.rs`](specifications/modules/websocket.md)
- [`quic.rs`](specifications/modules/quic.md)
- [`retry.rs`](specifications/modules/retry.md)
- [`timeout.rs`](specifications/modules/timeout.md)
- [`rate_limit.rs`](specifications/modules/rate_limit.md)
- [`bandwidth.rs`](specifications/modules/bandwidth.md)
- [`proxy.rs`](specifications/modules/proxy.md)
- [`offline.rs`](specifications/modules/offline.md)
- [`policy.rs`](specifications/modules/policy.md)

## Proposed decision interfaces

The request coordinator resolves networking.request_deadline_ms once and intersects it with caller and lease time. The endpoint, address set and credential audience are separate policy subjects. Recheck each before connect, each hop and each send. Disable automatic redirects, environment proxies and internal transport retries. Only a fully validated body may produce a body reference. Preserve the send boundary on error and account for received bytes even if discarded.

Each file defines a crate-private decision port behind the primary API. The composition root supplies an authenticated adapter with a pinned workspace, purpose, caller, policy revision, cancellation source and finite resource lease. The exclusive receiver serializes local adapter calls. Stateless checks retain no input after return. Shared mutations require an owner transaction or compare-and-swap even across different adapter instances. Never hold a local lock while calling another service.

The local Id alias denotes a nonzero 16-byte identifier in network order validated for its named role. Hash is a 32-byte SHA-256 digest referencing verified immutable bytes. IDs and digests alone confer no privileges. Inputs such as eligibility flags, times and balances come from trusted adapters under the same revision. Byte counts are unsigned octets, timestamps are local monotonic milliseconds and capability sets are unsigned bit masks with unknown required bits rejected. Slices and strings are borrowed only for the call. Copy retained values under a separate reservation. Return owned values. These are in-process projections, with no direct serialization or new database schema.

Reject unsupported controls and missing limits before allocating. Apply the tightest profile, operation and backend bounds on bytes, items and duration. Check authentication before exposing state, then validate bindings and freshness before spending quota. Use checked arithmetic and return Limit on overflow. Cancellation before effects releases unspent reservations. Recheck authority and deadline at dispatch. After a possible effect, preserve the intent and report Unknown until authoritative reconciliation. Committed outcomes survive cancellation. Log only safe error code, correlation ID and revision. Retry only proven safe operations within the original deadline and attempt limit.

For each file compile the Rust block as an isolated test crate with rustc --edition 2021 --test -Dwarnings and run the resulting binary. The executable predicate checks one local invariant. The accompanying scenario additionally requires a synthetic service fixture with call counts, observed revision and redacted evidence. Adapter implementation, persistence and transport qualification where relevant, limit calibration and independent review remain open.
