# Proposed CLI gateway handover

Scope covers argument parsing, classification, dispatch and status output. The [command reference](../../../documentation/cli/commands.md) governs the published verbs. The [grammar](../../../contracts/acceptance/cli/arguments.rs) and [adapter](../../../contracts/acceptance/cli/gateway.rs) compile together. This is a proposed clarification of where a revision applies. It needs review from the command owners before use by a live client.

## Request classes

The caller supplies a nonzero correlation identity for every invocation. A repeated logical mutation uses a stable idempotency identity bound to principal, workspace, command, normalized operands, any revision and immutable input digests. A new identity must never be invented on transport failure. The numeric identity in the fixture is a local stand-in. A read is observation only. A create requests a new operation or an idempotent initialization. A change compares an expected revision under current authority at the owning service. These classes confer no privilege.

| Family | Read | Create | Change |
| --- | --- | --- | --- |
| Bootstrap | doctor, status | init | |
| Repository | inspect, instructions, review | clone | index |
| Assignment | status | create | plan, run, pause, resume, cancel, verify |
| Agent | list, inspect | | configure |
| Model | search | download, import | load, unload, benchmark |
| Workflow | validate | run | replay |
| Memory | search | export | purge |
| Security | audit, permissions | | revoke |
| Server | | start | stop |
| Mesh | nodes, status | join | |

Only change accepts `--expected-revision` in the proposal and requires it. A repository index also needs `--revision` for source selection. Keep the two domains independent. A read such as review may return a preview but cannot publish it. Model benchmarks here alter the model qualification record. Workflow validation cannot launch work. The lifecycle supervisor resolves server identity under the selected workspace and verifies its generation before stop. A mesh invitation is a reference only. New operation requests still require destination and capability approval.

## Interface and decision order

1. The caller of `invoke` owns the token storage, request identity, bounded scratch slice, streams and authenticated gateway adapter. Resolve finite byte admission and a monotonic cutoff before reading any external manifest. The caller must reject invalid UTF-8 before building the argument slice. The fixture starts with decoded arguments.
2. `arguments::parse` borrows strings until return from submission. `prepare` validates workspace presence and the table above, producing `Request<'a>` or Usage. Preserve the parsed command variant and original literal data. Each family uses its matching variant from the grammar. The gateway binds resolved files once and validates domain identifiers, grant, immutable target and current policy before effects. Retained work must own an admitted copy. A local parse failure opens no session.
3. Call `Gateway::connect` once. Authentication denial precedes any protected data. Failed compatibility or unavailability before submission yields exit 4. Submit at most once through `Gateway::submit`. The live implementation must check scope before revision or receipt existence. A missing authorization gives 3, stale precondition or conflicting identity gives 6, failed or uncertain execution gives 5. After a lost reply, query by original identity under live authority. Any accepted but unresolved request stays pending.
4. An operation may return Queued, Committed or Completed. Wait is observation only for assignment run and workflow run. Losing observation cannot retract a receipt. Interrupting an observer gives 130. Cancellation of the underlying operation needs its own authorized request.
5. `render` produces one newline-terminated record using an admitted scratch slice, then writes and flushes. It accepts finite public vocabulary, numbers and opaque receipt references only. JSON encodes identifiers and revisions as decimal strings to preserve integer precision. Error objects expose code, request ID, safe summary and retryability. Unknown outcomes prohibit unconditional retry. Human failures use stderr. A short scratch slice produces no partial bytes. Stream failure after writing starts gives exit 5 without a second write attempt at the record level. Retain durable outcomes for correlation.

## Verification and remaining boundaries

Run `rustc --edition 2021 --test -Dwarnings contracts/acceptance/cli/gateway.rs -o /tmp/zipporah-gateway-tests` and `/tmp/zipporah-gateway-tests` from the repository root. The suite enumerates all 39 operations with and without numeric preconditions. It exercises denial before stale revision, pre-connect syntax errors, unavailable transport, reply loss, partial write, flush failure, input redaction and exact JSON output. The family fixtures in [model.rs](../../../contracts/acceptance/cli/model.rs) test selected service decisions separately.

Live IPC, authentication, manifest pinning, approved numeric budgets, full command-specific response payloads, observer deadlines and recovery persistence remain integration work. An in-memory receipt does not prove durability. No public transport version or live permission is created by this proposal.
