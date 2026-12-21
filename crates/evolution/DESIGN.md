# Evolution crate design

**Contract version** 1.0. Master design §57. Planned implementation.

## Responsibility and dependencies

Stage in isolated worktree, compare against fixed evaluation set and policy baseline, require independent human review, release via normal deployment process.

First-party dependencies: [foundation](../foundation/DESIGN.md), [governance](../governance/DESIGN.md), [verification](../verification/DESIGN.md), [repository](../repository/DESIGN.md)

- [Evolution](../../specifications/3500-evolution/evolution.md)

## API and data

The operation names below define the crate boundary. Put typed requests, results and record definitions in the modules shown under Source layout. The caller supplies validated identifiers and a deadline where execution can block. Return a typed result. Accept cancellation for long operations and preserve an outcome when cancellation arrives after a durable commit.

- `submit_proposal(diff)`
- `evaluate(candidate)`
- `request_review()`
- `promote(receipt)`

Record families: EvolutionProposal, baseline, independent evaluation and approval receipt. Encode durable records versioned at the storage boundary. Use immutable digest references for payloads and revision-checked writes for mutable state. Bare integers crossing a boundary must have explicit units.

### Primary typed interface

The following contract uses Rust-shaped signatures. Names such as `Result<T>` refer to this crate's typed error result, and adapter-specific handles remain opaque to callers.

- `EvolutionProposal { id, base_revision, diff_digest, objective, policy_delta, evaluation_manifest }`
- `Evaluation { plan_digest, observations, comparison, findings }`

- `evaluate(proposal: EvolutionProposal, baseline: EvaluationManifest) -> Result<Evaluation>`

## Failure, safety and resource limits

Self-proposals confer no write or deploy rights. Governance, security and verification changes require distinct owner approval. Avoid learning from private data without consent.

- `ReviewRequired`
- `EvaluationRegressed`
- `GovernanceChangeDenied`

Report the specific limiting field or missing capability and preserve safe status/evidence. A transient failure is retryable only at a documented idempotent boundary. Revalidate permissions before retries and reconcile uncertain effects before repeating writes.

## Source layout

Keep the master specification's module ownership and move a module only with an approved boundary change.

```text
crates/evolution/src/
├── lib.rs
├── error.rs
├── proposal.rs
├── experiment.rs
├── baseline.rs
├── evaluation.rs
├── benchmarking.rs
├── regression.rs
├── candidate.rs
├── policy.rs
├── review.rs
├── approval.rs
├── migration.rs
├── rollback.rs
└── history.rs
```

## Implementation and acceptance

Implement value types and validation first. Wire the successful path through its typed interface and dependency ports. Add failure and cancellation handling before promoting the feature. Then verify this crate's contract with deterministic and negative fixtures.

Test attempted self-grant and proposal that weakens evidence gate.

## Planned source-file contracts

The entries below specify file ownership, required behavior and test cases. The internal decision interfaces are candidates for review.

- [`lib.rs`](specifications/modules/lib.md)
- [`error.rs`](specifications/modules/error.md)
- [`proposal.rs`](specifications/modules/proposal.md)
- [`experiment.rs`](specifications/modules/experiment.md)
- [`baseline.rs`](specifications/modules/baseline.md)
- [`evaluation.rs`](specifications/modules/evaluation.md)
- [`benchmarking.rs`](specifications/modules/benchmarking.md)
- [`regression.rs`](specifications/modules/regression.md)
- [`candidate.rs`](specifications/modules/candidate.md)
- [`policy.rs`](specifications/modules/policy.md)
- [`review.rs`](specifications/modules/review.md)
- [`approval.rs`](specifications/modules/approval.md)
- [`migration.rs`](specifications/modules/migration.md)
- [`rollback.rs`](specifications/modules/rollback.md)
- [`history.rs`](specifications/modules/history.md)

## Internal decision interfaces

Each crate-private method takes an immutable receiver bound by the caller to one authenticated principal, workspace, capability set, policy revision, record revision, monotonic deadline and cancellation signal. Keys are immutable SHA-256 content references to versioned scoped records or their canonical identifiers. A key carries no authority. Verified flags and observed counts come only from the declared dependency adapters under that snapshot. Never decode them as client assertions. Borrowed slices live only through the call. Returned values are owned.

Resolve the active profile and tighter backend bounds before admission. Reject missing bounds, excessive bytes, count, depth or work as Limit. Validate scope before revealing state. Check cancellation and deadline at entry, each bounded iteration and before handoff. Never wrap counters. Charge scans including nested comparisons against remaining work. Reject malformed inputs as Invalid unless a more specific error is given. Use stable key order for ties. Hold no lock during external calls. Stage results privately and release temporary charges on all exits. The caller rechecks the epoch and original revision before publishing. Discard stale decisions and reconcile ambiguous submissions by pinned identity before retry. Record only the test ID, outcome and scoped evidence reference in ordinary diagnostics.

These decisions have no independent persistence or wire format. Owning adapters enforce version checks and durable transitions. Tests use synthetic values and reduced key representations to exercise one predicate per file. Run the extracted Rust fence with `rustc --edition 2021 --test case.rs -o case-tests && ./case-tests`. Exercise the complete fixture in the integrated owner before acceptance. Independent review, adapter qualification and measured resource limits remain open.

The following types live at the crate root. Each module imports the subset it uses.


    pub type Key = [u8; 32];
    pub enum Fault { Invalid, ScopeDenied, Stale, Conflict, Limit, Cancelled, Unsupported, GovernanceChangeDenied, BaselineUnavailable, ReviewRequired, RecoveryBlocked, EvaluationRegressed }
    pub enum Gate { Passed, Failed, Skipped, Inconclusive }
