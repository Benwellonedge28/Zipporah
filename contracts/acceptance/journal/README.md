# Local journal implementation

This change extends Foundation commit 85422ea. The integration tests in src/lib.rs compose three new Safe Rust libraries. The journal package is a test consumer only.

- crates/configuration/src/lib.rs validates normalized integer fields and rejects missing, duplicate and unknown keys. An offline requirement cannot be weakened. The caller supplies the observed layer size, trusted cap and mandatory policy. The canonical bytes cover this projection only.
- crates/storage/src/lib.rs uses one redb file per stream. A single immediate transaction commits an immutable record with its event ID, transaction ID, three uniqueness indexes, sequence and head. A retry with the same bytes returns its original sequence. A changed retry fails. The 48-byte header counts toward the smaller of the configured record cap and 1 MiB. The admission callback receives the row size plus 88 bytes for three ID indexes, the sequence key and head value. The caller must reserve backend overhead and check available disk space separately. The callback runs under the writer lock and must not perform I/O.
- crates/events/src/lib.rs exposes an exclusive cursor and one outstanding sequence. A consumer may read an unacknowledged entry again. It must persist processing evidence and its checkpoint before acknowledgement. No cursor is persisted by the subscription.

## Verification

Run from the repository root with Rust 1.100.1, Cargo, rustfmt and Clippy. With all four packages cached, run the following.

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --frozen -- -D warnings
cargo test --workspace --frozen
cargo test --workspace --release --frozen
```

For the offline acceptance build follow contracts/acceptance/README.md. The disk tests require Linux. The journal restart test invokes its ignored child entry point twice, exiting before staging and after commit. The concurrent test alternates exact replays and conflicting requests over 32 sequences. The storage unit test injects a missing row.

## Limits and recovery

Use a new private test directory. This is an experimental insert-only format. There is no upgrade path or compatibility promise. Keep existing stores separate. After an uncertain commit, reopen the same file and retry only the identical authorized request. Do not replace a damaged file with an empty one.

The initial implementation does not parse general TOML, issue grants, implement full batch mutation or object storage, verify payload digests, or persist subscriber sessions. New disk rehearsals and full backup tests in contracts/acceptance/storage/disk exercise separate fixtures. The new journal itself has no qualified backup, power-loss recovery or multi-host behavior. Production dependency review and independent design review remain open.

## Cooperative execution

This extension begins at d1faded. From the extracted workspace with the four pinned dependencies cached, run the following commands.

```sh
cargo run --frozen -p journal --example local
cargo test --frozen -p resources -p journal
```

The example uses temporary synthetic input and three independent redb journals for dispatch, launch and results. It runs a trusted word count in the calling thread. Its resource budget counts the declared reservation only. No model, external provider or shell command is executed by the task.

- crates/resources/src/lib.rs subtracts headroom from supplied capacity and reserves declared bytes atomically. The private reservation returns its debit on drop. This assumes synchronous work ends before return. It does not measure or constrain the OS.
- crates/scheduler/src/lib.rs implements one priority class, bounded FIFO queues, and least-recently-dispatched workspace ordering. It restores turn order by scanning a dedicated journal within a caller-supplied limit. Unstarted queues remain in memory. Use one scheduler per journal and supply authorized jobs with stable unique IDs. A replay cannot reissue a dispatch.
- crates/runtime/src/lib.rs checks authority, cancellation and deadline before claiming, before execution and after return. Trusted code must cooperate with the gate during execution. A separate durable launch marker blocks duplicates. Results are returned to the caller, which owns subsequent publication and reconciliation.
- crates/storage/src/lib.rs distinguishes a new insertion from an exact replay under the same write transaction. Existing insert callers still receive the original sequence number.

The integration tests in src/execution.rs interrupt a child immediately before entering the body and during the body. Both committed claims remain consumed. Child entry points marked ignored are explicitly invoked by parent tests. A missing result requires reconciliation. Do not delete the launch journal to retry. The demo uses disposable data only.

Native containment, detached tasks, model eviction, authoritative distributed leases, production retries and cross-journal atomic publication remain outside this implementation. The fixtures do not qualify any of those features.

## Linux queue acceptance example

This example uses the workspace lockfile and the local scheduler, runtime and storage crates. It runs one trusted UTF-8 word count per invocation. Use synthetic input in a fresh private directory on a local filesystem. The journals retain plaintext. The example assumes all journal files stay together and only this runner changes them. It has no service connection or daemon authority.

```sh
cargo build --frozen -p journal --example queue
q="${CARGO_TARGET_DIR:-target}/debug/examples/queue"
d=$(mktemp -d)/jobs
"$q" init "$d"
printf 'one two' | "$q" submit "$d" 9
"$q" run "$d"
"$q" status "$d" 9
python3 contracts/acceptance/journal/check_queue.py "$q"
cargo test --frozen -p journal --example queue
```

IDs are canonical positive decimal u64 values. A repeated ID requires identical input and retains its original queue position and lifetime. Each directory accepts 128 submissions over its lifetime, each at most 1024 bytes. The single workspace runs eligible jobs in submission order. Directory lock contention gets four retries before any dispatch. The one-hour deadline uses the Linux boot ID and suspend-inclusive uptime. A reboot, missing clock evidence or a reading before submission prevents dispatch.

A claim or launch without a result yields `recovery_required`. The example skips that job and leaves its records intact for manual investigation. The process test simulates missing publication using disposable journals. This does not establish power-loss durability, atomicity across files or safe retry of external effects. This command is a developer fixture separate from the product CLI.

## Restartable scheduler retry decisions

The v1.1 retry fixture in `contracts/acceptance/journal/tests/retry.rs` exercises `crates/scheduler/src/retry.rs` against the storage journal. Run `cargo test --frozen -p journal --test retry` with the workspace dependencies cached.

Give each job a dedicated retry journal. Supply a trusted recorded outcome, a consecutive count of actual dispatches, verified release and effect evidence, and timestamps in the original continuous clock domain. Capacity deferrals stay outside that count. The delay is the capped base plus a single injected uniform jitter sample. Accepted waits survive reopen. A changed binding or a superseded decision fails closed.

The coordinator still owns durable dispatch accounting, recording terminal stops, checking authority and lease ownership, and consuming a due retry exactly once. The Linux queue example implements this for a single trusted, effect-free word count under a directory lock. It uses a fixed 500 ms delay with zero jitter and three total dispatches per job. The first attempt retains the original job ID. Later attempts use the upper 64 bits for the retry number. Each attempt has one immutable result row containing either a count or a transient failure and its elapsed timestamp. The runner reconstructs the job state from these rows. Keep the per-job retry files alongside the other journals.

To simulate two transient failures with the example built above, run the following commands.

```sh
printf 'retry this' | "$q" submit "$d" 10
ZIP_QUEUE_FIXTURE_FAILURES=2 "$q" run "$d"
"$q" status "$d" 10
```

The environment variable affects only the synthetic task. It makes the specified number of initial attempts return before counting. Without injection the task normally succeeds immediately. The runner verifies resource release, saves the failure and obtains a scheduler decision before sleeping outside the lock. After interruption, run the same command again to resume. The status command reports `retry_wait`, `retry_ready` or `failed` for known failures. A missing outcome still requires recovery. The process checks interrupt a sleeping runner and race two replacements. These tests cover one local filesystem and cooperative locking.

## Atomic publication in the Linux queue example

The queue in `contracts/acceptance/journal/examples/queue.rs` uses `Journal::insert_guarded` from `crates/storage/src/lib.rs`. A single redb transaction publishes the inline outcome, attempt receipt, event identity and sequence. The status reader derives completion directly from the committed count. A terminal success or exhausted failure reserves one event ID per job by setting its top bit. Retryable failures retain attempt-specific event IDs. Earlier rows using attempt IDs for terminal events remain readable. The new uniqueness constraint applies to newly written terminal events. Use only the updated runner with directories it has written.

The final guard checks the cooperative runtime gate after staging and before commit. Exact replay returns the stored receipt. A rejected guard rolls back the staged row and indexes. A lost acknowledgement requires reading the journal again. Missing results after launch remain quarantined. This boundary covers one journal and inline results. Claims, launches, external artifacts and distributed leases stay outside the transaction.

Run `cargo test --frozen -p journal --test publication` to check rollback, receipt replay and conflicting terminal writes. The process check above also exits the runner after staging and immediately after commit, before printing an acknowledgement. It reopens the directory and verifies recovery, absence of duplicate execution and continued writes. These tests simulate process loss on a local filesystem. They do not simulate power loss.

## Containment readiness

The implementation in `crates/runtime/src/isolation.rs` and tests in `contracts/acceptance/journal/tests/isolation.rs` cover the simulated cases in ZIP-RUNTIME-ISOLATION-T01. Run `cargo test --frozen -p journal --test isolation`. The parent crash test invokes the ignored child twice. It terminates a test process immediately before and after writing a synthetic body marker.

A trusted supervisor must supply exactly one durable, exclusive slot journal for each attempt and retain the matching reservation through cleanup. The slot binds installation, attempt, locator, adapter edition, required controls and reserved bytes. It records a cleanup obligation before preparation, independently requests inspection of the blocked context, consumes the launch claim, and checks installed controls and live permission again before dispatch. A consumed claim stays closed through restart. Only a trusted whole-group absence and accounting observation matching the binding can settle the slot. An unavailable journal or unknown observation requires recovery.

| Readiness check | Current evidence | Remaining work |
| --- | --- | --- |
| Missing controls and stale locator | Simulated capability, installation and identity failures | Verify actual OS controls independently on a supported host |
| Launch once | Process interruption, reopen, revoked permission and duplicate attempts | Bind the slot to the coordinator's unique attempt index |
| Cleanup | Rejected settlement writes keep the obligation open | Qualify native tree termination and independent usage settlement |
| Product entry point | Offline queue runs trusted code only | Connect the daemon and CLI after adapter qualification |

The adapter interface is a trusted integration boundary. The runtime ships no native adapter here. Do not use this example to execute untrusted programs. The original single-attempt Slot uses an external process-local reservation. The installation ledger below has separate accounting. Native orphan prevention and checkpoint recovery have not been qualified.

## Durable installation holds and stop recovery

The `Ledger` in `crates/runtime/src/isolation.rs` is a single-writer runtime prototype. Use a dedicated journal for one installation and pass every admission for that memory budget through the same ledger. Do not share the budget with a separate pool or use the older slot file format. The runtime owns storage access so the Resources crate keeps its existing dependency graph.

Registration reserves the requested bytes before preparation. The ledger replays registrations, launch claims, stop causes and settlements on reopen. Available bytes equal measured capacity less headroom and unresolved holds, floored at zero. A capacity reduction can block new work while cleanup remains available. Attempt and locator IDs cannot be reused. The prototype bounds replay at 4,096 lifetime attempts with up to four rows each. The supplied admission cap can tighten this limit to zero without blocking recovery. No compaction or automatic rotation is implemented.

The first accepted stop cause is durable before notification. Grace ends at the earliest applicable task, control or grace deadline. A recovered stop has no fresh grace period. An unknown observation retains the hold. A trusted adapter must verify group absence and usage settlement before the release row can commit. The stop path is synchronous and assumes bounded adapter calls and a trusted supervisor. No native signal or OS memory enforcement is provided.

Run `cargo test --frozen -p journal --test isolation` for process interruption, contention, capacity reductions, stale identity, stop revocation, settlement failure and replay. The two ignored child entry points are invoked by their parent tests. The synthetic host proves protocol transitions only. The offline queue still uses its own cooperative pool. A production coordinator must route all workers through one authority, fence owner changes, qualify native controls and supply verified accounting evidence.
