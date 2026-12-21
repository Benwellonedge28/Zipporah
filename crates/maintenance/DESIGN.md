# Maintenance crate design

**Contract version** 1.0. Master design §56. Planned implementation.

## Responsibility and dependencies

Plan under directory and storage scopes, verify replacement signature, stage backup and apply within maintenance window. Prune only unreachable, unpinned objects.

First-party dependencies: [foundation](../foundation/DESIGN.md), [storage](../storage/DESIGN.md), [audit](../audit/DESIGN.md), [verification](../verification/DESIGN.md)

- [Maintenance](../../specifications/3400-maintenance/maintenance.md)

## API and data

The operation names below define the crate boundary. Put typed requests, results and record definitions in the modules shown under Source layout. The caller supplies validated identifiers and a deadline where execution can block. Return a typed result. Accept cancellation for long operations and preserve an outcome when cancellation arrives after a durable commit.

- `check(profile)`
- `stage_update(manifest)`
- `prune(plan)`
- `reconcile()`

Record families: MaintenancePlan, signed manifest, retained-object reachability and result. Encode durable records versioned at the storage boundary. Use immutable digest references for payloads and revision-checked writes for mutable state. Bare integers crossing a boundary must have explicit units.

### Primary typed interface

The following contract uses Rust-shaped signatures. Names such as `Result<T>` refer to this crate's typed error result, and adapter-specific handles remain opaque to callers.

- `MaintenancePlan { target_scope, action, preconditions, window, prior_manifest, authorized_effects }`
- `PruneCandidate { digest, bytes, reference_age }`

- `prune(plan: MaintenancePlan, grant: GrantRef) -> Result<MaintenanceReceipt>`

## Failure, safety and resource limits

No automatic destructive cleanup by default. Keep backups required by retention. Pause on active database migration or low disk.

- `UpdateUntrusted`
- `ObjectPinned`
- `RollbackFailed`

Report the specific limiting field or missing capability and preserve safe status/evidence. A transient failure is retryable only at a documented idempotent boundary. Revalidate permissions before retries and reconcile uncertain effects before repeating writes.

## Source layout

Keep the master specification's module ownership and move a module only with an approved boundary change.

```text
crates/maintenance/src/
├── lib.rs
├── error.rs
├── monitoring.rs
├── dependency_updates.rs
├── vulnerability_management.rs
├── technical_debt.rs
├── regression_detection.rs
├── compatibility.rs
├── backup.rs
├── recovery.rs
├── cleanup.rs
├── lifecycle.rs
└── reporting.rs
```

## Implementation and acceptance

Implement value types and validation first. Wire the successful path through its typed interface and dependency ports. Add failure and cancellation handling before promoting the feature. Then verify this crate's contract with deterministic and negative fixtures.

Restore after interrupted update and verify artifact retention.

## Planned source-file contracts

The entries below specify file ownership, required behavior and test cases. Local decision examples are candidates. Service qualification and independent review remain open.

- [`lib.rs`](specifications/modules/lib.md)
- [`error.rs`](specifications/modules/error.md)
- [`monitoring.rs`](specifications/modules/monitoring.md)
- [`dependency_updates.rs`](specifications/modules/dependency_updates.md)
- [`vulnerability_management.rs`](specifications/modules/vulnerability_management.md)
- [`technical_debt.rs`](specifications/modules/technical_debt.md)
- [`regression_detection.rs`](specifications/modules/regression_detection.md)
- [`compatibility.rs`](specifications/modules/compatibility.md)
- [`backup.rs`](specifications/modules/backup.md)
- [`recovery.rs`](specifications/modules/recovery.md)
- [`cleanup.rs`](specifications/modules/cleanup.md)
- [`lifecycle.rs`](specifications/modules/lifecycle.md)
- [`reporting.rs`](specifications/modules/reporting.md)

## Local decision boundary

The job owner pins an immutable target revision, manifest, approved operation list, bounded maintenance window, resource profile and policy epoch. Reject missing limits on scan entries, bytes, time or staging space. Pause during active migration or insufficient headroom. Retain backup roots and recovery objects until a verified restore and the end of retention. Never prune automatically on disk pressure.

Serialize state updates by expected revision under the job lease. Record the approved intent and audit reference before mutation. Revalidate pins, reachability, grant and epoch at publication. An interrupted write requires inspection by intent ID before any retry. Hold uncertain data in quarantine and preserve the prior selector. Map invalid signatures to UpdateUntrusted, protected objects to ObjectPinned and failed restoration to RollbackFailed. Separate inconclusive observations from permission or capacity errors.

The v1 examples are internal Safe Rust decisions. Numeric identities stand for validated scoped handles and digest arrays contain SHA-256 bytes. Inputs come from the named owner ports and must be admitted before entry. A boolean prerequisite is an authenticated observation in the fixture. Never accept it directly from a requester. These synchronous decisions own no persistent state or external resources. An absent prerequisite blocks action. Recheck cancellation and version before consuming any positive result. Preserve confirmed effects if cancellation races with publication.

Run each Local decision v1 Rust block in isolation with `rustc --edition 2021 --test -Dwarnings case.rs -o case` and `./case`. The expected values cover the local predicate. Execute the separate acceptance requirement against the integrated owner before claiming conformance.
