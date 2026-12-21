# Plugins crate design

**Contract version** 1.0. Master design §51. Planned implementation.

## Responsibility and dependencies

Verify signed manifest and artifact, review requested imports, bind only approved host capabilities, meter guest and capture limited output.

First-party dependencies: [foundation](../foundation/DESIGN.md), [governance](../governance/DESIGN.md), [sandbox](../sandbox/DESIGN.md), [storage](../storage/DESIGN.md)

- [Plugins](../../specifications/2900-plugins/plugins.md)

## API and data

The operation names below define the crate boundary. Put typed requests, results and record definitions in the modules shown under Source layout. The caller supplies validated identifiers and a deadline where execution can block. Return a typed result. Accept cancellation for long operations and preserve an outcome when cancellation arrives after a durable commit.

- `install(manifest)`
- `enable(id)`
- `invoke(id, interface, args)`
- `revoke(id)`

Record families: PluginManifest, signer, component digest, granted imports and activation record. Encode durable records versioned at the storage boundary. Use immutable digest references for payloads and revision-checked writes for mutable state. Bare integers crossing a boundary must have explicit units.

### Primary typed interface

The following contract uses Rust-shaped signatures. Names such as `Result<T>` refer to this crate's typed error result, and adapter-specific handles remain opaque to callers.

- `PluginManifest { id, interface_versions, content_digest, signer, host_imports, max_memory_bytes, max_fuel }`
- `Activation { id, generation, grant_id }`

- `invoke(id: PluginId, interface: InterfaceId, input: PluginInput, cancel: Cancellation) -> Result<PluginOutput>`

## Failure, safety and resource limits

No unrestricted native dynamic loading. Memory/fuel and registry quotas required. Fail closed on unavailable sandbox or incompatible interface.

- `InvalidSignature`
- `ImportDenied`
- `FuelExhausted`
- `PluginRevoked`

Report the specific limiting field or missing capability and preserve safe status/evidence. A transient failure is retryable only at a documented idempotent boundary. Revalidate permissions before retries and reconcile uncertain effects before repeating writes.

## Source layout

Keep the master specification's module ownership and move a module only with an approved boundary change.

```text
crates/plugins/src/
├── lib.rs
├── error.rs
├── plugin.rs
├── manifest.rs
├── registry.rs
├── loader.rs
├── installer.rs
├── lifecycle.rs
├── compatibility.rs
├── permissions.rs
├── signatures.rs
├── sandbox.rs
├── host.rs
├── wasm.rs
├── process.rs
├── marketplace.rs
└── updates.rs
```

## Implementation and acceptance

Implement value types and validation first. Wire the successful path through its typed interface and dependency ports. Add failure and cancellation handling before promoting the feature. Then verify this crate's contract with deterministic and negative fixtures.

Test denied imports, timeout termination, revocation and upgrade rollback.

## Planned source-file contracts

The entries below specify file ownership, required behavior and test cases. These proposed decision contracts require independent semantic review and live adapter qualification.

- [`lib.rs`](specifications/modules/lib.md)
- [`error.rs`](specifications/modules/error.md)
- [`plugin.rs`](specifications/modules/plugin.md)
- [`manifest.rs`](specifications/modules/manifest.md)
- [`registry.rs`](specifications/modules/registry.md)
- [`loader.rs`](specifications/modules/loader.md)
- [`installer.rs`](specifications/modules/installer.md)
- [`lifecycle.rs`](specifications/modules/lifecycle.md)
- [`compatibility.rs`](specifications/modules/compatibility.md)
- [`permissions.rs`](specifications/modules/permissions.md)
- [`signatures.rs`](specifications/modules/signatures.md)
- [`sandbox.rs`](specifications/modules/sandbox.md)
- [`host.rs`](specifications/modules/host.md)
- [`wasm.rs`](specifications/modules/wasm.md)
- [`process.rs`](specifications/modules/process.md)
- [`marketplace.rs`](specifications/modules/marketplace.md)
- [`updates.rs`](specifications/modules/updates.md)

## Proposed decision interfaces

Keep signed package identity separate from instance authority. Stage immutable bytes in storage. Governance approves exact grants and sandbox controls before activation. A registry transaction fences prior generations before exposing new ones. Reject native dynamic loading. Keep guest memory, fuel, output and cleanup bounded, including descendants. Quarantine unreaped instances until the supervisor confirms teardown.

Each file defines a crate-private decision port behind the primary API. The composition root supplies an authenticated adapter with a pinned workspace, purpose, caller, policy revision, cancellation source and finite resource lease. The exclusive receiver serializes local adapter calls. Stateless checks retain no input after return. Shared mutations require an owner transaction or compare-and-swap even across different adapter instances. Never hold a local lock while calling another service.

The local Id alias denotes a nonzero 16-byte identifier in network order validated for its named role. Hash is a 32-byte SHA-256 digest referencing verified immutable bytes. IDs and digests alone confer no privileges. Inputs such as eligibility flags, times and balances come from trusted adapters under the same revision. Byte counts are unsigned octets, timestamps are local monotonic milliseconds and capability sets are unsigned bit masks with unknown required bits rejected. Slices and strings are borrowed only for the call. Copy retained values under a separate reservation. Return owned values. These are in-process projections, with no direct serialization or new database schema.

Reject unsupported controls and missing limits before allocating. Apply the tightest profile, operation and backend bounds on bytes, items and duration. Check authentication before exposing state, then validate bindings and freshness before spending quota. Use checked arithmetic and return Limit on overflow. Cancellation before effects releases unspent reservations. Recheck authority and deadline at dispatch. After a possible effect, preserve the intent and report Unknown until authoritative reconciliation. Committed outcomes survive cancellation. Log only safe error code, correlation ID and revision. Retry only proven safe operations within the original deadline and attempt limit.

For each file compile the Rust block as an isolated test crate with rustc --edition 2021 --test -Dwarnings and run the resulting binary. The executable predicate checks one local invariant. The accompanying scenario additionally requires a synthetic service fixture with call counts, observed revision and redacted evidence. Adapter implementation, persistence and transport qualification where relevant, limit calibration and independent review remain open.
