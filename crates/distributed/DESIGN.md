# Distributed crate design

**Contract version** 1.0. Master design §48. Planned implementation.

## Responsibility and dependencies

Authenticate node, filter by policy and locality, reserve capacity, issue short lease with fencing token, recheck result and artifact digests at coordinator.

First-party dependencies: [foundation](../foundation/DESIGN.md), [networking](../networking/DESIGN.md), [resources](../resources/DESIGN.md), [scheduler](../scheduler/DESIGN.md), [synchronization](../synchronization/DESIGN.md)

- [Distributed](../../specifications/2700-distributed/distributed.md)

## API and data

The operation names below define the crate boundary. Put typed requests, results and record definitions in the modules shown under Source layout. The caller supplies validated identifiers and a deadline where execution can block. Return a typed result. Accept cancellation for long operations and preserve an outcome when cancellation arrives after a durable commit.

- `register_node(identity)`
- `advertise(capacity)`
- `lease(task)`
- `accept_result(worker_epoch)`

Record families: NodeAdvertisement, task lease, epoch, artifact and evidence manifest. Encode durable records versioned at the storage boundary. Use immutable digest references for payloads and revision-checked writes for mutable state. Bare integers crossing a boundary must have explicit units.

### Primary typed interface

The following contract uses Rust-shaped signatures. Names such as `Result<T>` refer to this crate's typed error result, and adapter-specific handles remain opaque to callers.

- `WorkerLease { node_id, task_id, epoch, issued_at, expires_at, input_manifest }`
- `WorkerResult { lease_id, task_id, epoch, artifacts, evidence }`

- `accept_result(result: WorkerResult, principal: NodePrincipal) -> Result<CoordinatorReceipt>`

## Failure, safety and resource limits

Remote execution opt-in. Expired or fenced workers cannot promote results. Keep state at owner node and bound retries per task.

- `NoEligibleNode`
- `LeaseLost`
- `RemoteResultInvalid`
- `Partitioned`

Report the specific limiting field or missing capability and preserve safe status/evidence. A transient failure is retryable only at a documented idempotent boundary. Revalidate permissions before retries and reconcile uncertain effects before repeating writes.

## Source layout

Keep the master specification's module ownership and move a module only with an approved boundary change.

```text
crates/distributed/src/
├── lib.rs
├── error.rs
├── node.rs
├── identity.rs
├── membership.rs
├── discovery.rs
├── registry.rs
├── heartbeat.rs
├── capabilities.rs
├── resources.rs
├── placement.rs
├── scheduler.rs
├── worker.rs
├── coordinator.rs
├── execution.rs
├── task_lease.rs
├── artifact_transfer.rs
├── checkpoint.rs
├── recovery.rs
├── partition.rs
├── reconciliation.rs
├── security.rs
└── metrics.rs
```

## Implementation and acceptance

Implement value types and validation first. Wire the successful path through its typed interface and dependency ports. Add failure and cancellation handling before promoting the feature. Then verify this crate's contract with deterministic and negative fixtures.

Test stale worker receipt, unexpected node capability and network partitions.

## Planned source-file contracts

The entries below specify file ownership, required behavior and test cases. These proposed decision contracts require independent semantic review and live adapter qualification.

- [`lib.rs`](specifications/modules/lib.md)
- [`error.rs`](specifications/modules/error.md)
- [`node.rs`](specifications/modules/node.md)
- [`identity.rs`](specifications/modules/identity.md)
- [`membership.rs`](specifications/modules/membership.md)
- [`discovery.rs`](specifications/modules/discovery.md)
- [`registry.rs`](specifications/modules/registry.md)
- [`heartbeat.rs`](specifications/modules/heartbeat.md)
- [`capabilities.rs`](specifications/modules/capabilities.md)
- [`resources.rs`](specifications/modules/resources.md)
- [`placement.rs`](specifications/modules/placement.md)
- [`scheduler.rs`](specifications/modules/scheduler.md)
- [`worker.rs`](specifications/modules/worker.md)
- [`coordinator.rs`](specifications/modules/coordinator.md)
- [`execution.rs`](specifications/modules/execution.md)
- [`task_lease.rs`](specifications/modules/task_lease.md)
- [`artifact_transfer.rs`](specifications/modules/artifact_transfer.md)
- [`checkpoint.rs`](specifications/modules/checkpoint.md)
- [`recovery.rs`](specifications/modules/recovery.md)
- [`partition.rs`](specifications/modules/partition.md)
- [`reconciliation.rs`](specifications/modules/reconciliation.md)
- [`security.rs`](specifications/modules/security.md)
- [`metrics.rs`](specifications/modules/metrics.md)

## Proposed decision interfaces

The coordinator alone owns task state. Check opt-in, membership revision, node and task identity, data locality, lease epoch, expiry and manifest evidence at dispatch and acceptance. The scheduler port submits owner transactions. Synchronization stages content and never decides acceptance. Track capacity and attempts per node and task. On uncertain delivery retain reservations until a verified release or teardown. Fence under the owner revision before replacement and reconcile effects independently.

Each file defines a crate-private decision port behind the primary API. The composition root supplies an authenticated adapter with a pinned workspace, purpose, caller, policy revision, cancellation source and finite resource lease. The exclusive receiver serializes local adapter calls. Stateless checks retain no input after return. Shared mutations require an owner transaction or compare-and-swap even across different adapter instances. Never hold a local lock while calling another service.

The local Id alias denotes a nonzero 16-byte identifier in network order validated for its named role. Hash is a 32-byte SHA-256 digest referencing verified immutable bytes. IDs and digests alone confer no privileges. Inputs such as eligibility flags, times and balances come from trusted adapters under the same revision. Byte counts are unsigned octets, timestamps are local monotonic milliseconds and capability sets are unsigned bit masks with unknown required bits rejected. Slices and strings are borrowed only for the call. Copy retained values under a separate reservation. Return owned values. These are in-process projections, with no direct serialization or new database schema.

Reject unsupported controls and missing limits before allocating. Apply the tightest profile, operation and backend bounds on bytes, items and duration. Check authentication before exposing state, then validate bindings and freshness before spending quota. Use checked arithmetic and return Limit on overflow. Cancellation before effects releases unspent reservations. Recheck authority and deadline at dispatch. After a possible effect, preserve the intent and report Unknown until authoritative reconciliation. Committed outcomes survive cancellation. Log only safe error code, correlation ID and revision. Retry only proven safe operations within the original deadline and attempt limit.

For each file compile the Rust block as an isolated test crate with rustc --edition 2021 --test -Dwarnings and run the resulting binary. The executable predicate checks one local invariant. The accompanying scenario additionally requires a synthetic service fixture with call counts, observed revision and redacted evidence. Adapter implementation, persistence and transport qualification where relevant, limit calibration and independent review remain open.
