# Embedded storage process tests

This standalone Linux fixture exercises the [backend contract](../../../../crates/storage/specifications/modules/backend.md) against a local redb database and same-directory file operations. It uses only newly created synthetic data. From this directory run `sh check.sh /absolute/path/redb-5.0.1.crate /absolute/path/libc-0.2.192.crate` with Cargo, rustfmt, rustc, tar, sha256sum and GNU timeout. Allow sufficient space for a private temporary build. The script verifies both archives against crates.io checksums before extraction and uses frozen offline resolution. A failed assertion, timeout or compiler error fails the run.

## Observations to require

The single-operation fixture injects every nonempty proper subset of its six transaction keys in a separate committed setup transaction. Replay must reject each of the 62 states and preserve all six observed values. This models inconsistent input. It does not establish that redb produces partial writes after a crash. Checking current values against a receipt is specific to this immutable fixture. Multi-operation stores must account for subsequent revisions and receipt retention.

- ZIP-STO-FIX-001 and ZIP-STORAGE-BACKENDS-REDB-T01. A child reports each requested boundary and waits. The parent kills it before promotion, after promotion, before metadata commit or after immediate commit. Reopen the private root after the child exits. Before promotion only staging may exist. After promotion the immutable object can exist without a reference. Record, link, generation, stream position, outbox and receipt must be absent until commit and present together afterward. Retry only after observing the original receipt state. An identical intent is idempotent and a conflicting one fails.
- ZIP-STO-FIX-002 and ZIP-STORAGE-BACKENDS-FILESYSTEM-T01. Two producers synchronize after flushing independent temporary siblings. No-replace linking converges on a single target. Compare against the exact known three bytes of the fixture. Refuse to overwrite an existing damaged object.
- STO-BACK-T01 through T03. Reject a second writer. Keep an older snapshot open through publication. Read an incompatible application schema through a read-only handle and verify that refusal leaves every database byte intact.
- ZIP-STORAGE-BACKUP-RESTORE-T01 and ZIP-STORAGE-BACKUP-VERIFICATION-T01. Copy a closed database and its sole reachable object to a new private backup and then a separate restore root. Require an exact entry set, verify every fixture row and object, and replay the original intent without another event. Reject extra, corrupt and missing entries before copying. This is a cold copy of a known store. No untrusted archive is accepted.

The fixture uses a fixed object name for the known bytes, an integer intent fingerprint, a single table and one logical operation. It never selects a live installation root. Only the harness-owned dirty database may be reopened for repair. This exercise does not qualify power failure, sync failures, cross-platform directory persistence, credential handling, production batch encoding, content hashing, encryption, admission, online backup, signed manifests or selector cutover. The active writer must be fenced separately during production recovery.

## Dependency proposal for the fixture

The locked Linux build selects redb 5.0.1 with std and libc 0.2.192 with default and std. Both declare MIT OR Apache-2.0. Archives are from https://static.crates.io/crates/redb/redb-5.0.1.crate and https://static.crates.io/crates/libc/libc-0.2.192.crate. Cargo.lock and the script record their SHA-256 values. No other package is resolved. Both packages have build scripts. The redb script configures fuzzing and conditional macOS linking. The libc script inspects target and compiler settings. Both dependencies expose unsafe implementation or platform bindings. First-party fixture code forbids unsafe code.

An exact package-name check of RustSec advisory-db revision c5d0516f42507460e57f18636b3dccc07e4344cb found no matching advisories for either name. Repeat with current advisories before adoption. Storage maintainers own backend compatibility and recovery testing. Platform maintainers must review native bindings on each supported target. Production dependency approval remains open.

## Interrupted recovery across journals

At base 717b302 the extended rehearsal in recovery.rs runs through the same check.sh command above. It starts with a scheduler recovery claim and eight held units. Four separate redb files represent trusted runtime observations, the resource ledger, scheduler state with outbox, and the consumer projection with marker and cursor. The parent kills a child immediately before and after each of the last three commits. It checks the exact durable prefix, runs recovery twice, injects changed content and a sequence gap, then reopens all stores and verifies final balances and counts.

Before each kill scenario the test checks missing runtime storage, another attempt, stale cleanup epoch, live occupancy, missing usage settlement, stale claim and conflicting settlement receipt. Missing storage blocks startup. Inconsistent evidence cannot authorize release. The checkpoint comparisons cover the contracts in these files.

- crates/resources/specifications/modules/allocation/lease.md
- crates/scheduler/specifications/modules/persistence.md
- crates/events/specifications/modules/deduplication.md

The test fixes one consumer, stream, operation and fenced recovery owner. It assumes authenticated observations and uses a numeric token for an already verified digest. It exercises process loss on Linux. Concurrent claim changes, real adapter authentication, envelope encoding, retry policy and power loss remain untested. This is a reference fixture.

## Restarted scheduler and competing processes

The retry.rs extension uses Rust 1.89 or newer for File::lock and Linux util-linux prlimit. Run the check.sh command above. The reference scenario draws on crates/scheduler/specifications/modules/{retry,deadline,persistence}.md and scheduler fixtures 001, 005 and 006 at b8e558f.

A child dies on either side of the immediate retry commit. The parent checks the durable revision, jitter and wake before recovery. A fixed synthetic clock stays at tick 20 during restart. Replaying at 25 must preserve tick 38. Independent negative probes use missing or different clock evidence, early wake, deadline equality and revoked authority. They are alternative observations, not a sequence of clock readings.

Two children wait on pipes and compete for one reservation intent under a shared advisory file lock and durable revision check. A third stale request must fail. The persisted charge stays at one because reservation precedes dispatch. This tests cooperating local processes only. Production clock attestation, multi-host coordination and external worker handoff remain open.

A separate child inherits a hard and soft limit of 32 descriptors. It must reach Linux EMFILE, close one handle and open another. This tests one kernel resource limit. It provides no filesystem, network or process-tree isolation.

## Distributed coordination at one owner

The distributed.rs rehearsal extends base e7877f3. Run check.sh as above. It exercises selected rules in crates/distributed/specifications/modules/{task_lease,coordinator,partition,reconciliation}.md. An anonymous pipe carries a receipt. Closing the reply reader forces a broken pipe after commit. Reopen the database to replay the receipt, record a different verified observation, then reopen again to verify that conflict blocks further decisions.

Two threads compete for each owner transaction. Across 64 acceptance versus fence races, either acceptance wins or the prior worker loses its lease. In 64 more races two fence requests must advance the epoch exactly once. Each race resets the synthetic row. A fence never assigns a replacement. Capacity remains held pending independent teardown evidence.

This fixture assumes one trusted authority and fixed task, policy and membership. Times, connectivity flags, manifest and verified distinct result tokens are synthetic. It exercises real local persistence and pipe failure. It does not qualify remote authentication, artifact hashing, replication, network partition detection or multi-host failover.
