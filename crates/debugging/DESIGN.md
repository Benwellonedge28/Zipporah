# Debugging crate design

**Contract version** 1.2 candidate. Master design §36. Planned implementation.

## Responsibility and dependencies

Group normalized diagnostics, reproduce in same toolchain and snapshot, vary one relevant dimension per attempt and capture deltas. Send proposed fixes through engineering.

First-party dependencies: [foundation](../foundation/DESIGN.md), [terminal](../terminal/DESIGN.md), [source-analysis](../source-analysis/DESIGN.md), [verification](../verification/DESIGN.md)

- [Debugging](../../specifications/2000-debugging/debugging.md)
- [Implementation interfaces](specifications/implementation-interfaces.md)
- [Cross-module conformance](specifications/cross-module-conformance.md)
- [Durable records](specifications/durable-records.md)
- [Platform qualification](specifications/platform-qualification.md)

## API and data

The operation names below define the crate boundary. Put typed requests, results and record definitions in the modules shown under Source layout. The caller supplies validated identifiers and a deadline where execution can block. Return a typed result. Accept cancellation for long operations and preserve an outcome when cancellation arrives after a durable commit.

- `collect_failure(execution)`
- `reproduce(case)`
- `localize(trace)`
- `propose_fix()`

Record families: FailureSignature, Reproduction, hypothesis with evidence and patch recommendation. Encode durable records versioned at the storage boundary. Use immutable digest references for payloads and revision-checked writes for mutable state. Bare integers crossing a boundary must have explicit units.

### Primary typed interface

The following Rust-shaped pseudocode sketches the public boundary. Compile the full signatures and type definitions during implementation. `Result<T>` represents the crate's typed result and adapter handles remain opaque.

- `Reproduction { source_revision, toolchain_digest, input_refs, failure_signature, attempts }`
- `Hypothesis { evidence_refs, falsification_check }`

- `reproduce(spec: Reproduction, cancel: Cancellation) -> Result<ReproductionResult>`

The [reproduction contract](specifications/modules/reproduction.md) binds permitted local synthetic fixtures and consumes the resolved attempt and deadline budget. [Hypotheses](specifications/modules/hypothesis.md) retain disconfirming observations. [Repair validation](specifications/modules/validation.md) qualifies exact candidates using actual evidence.

## Failure, safety and resource limits

Apply resolved `debugging.max_attempts` and `debugging.deadline_ms`; stop before the next attempt if either budget is exhausted. Redact logs before model input. Preserve partial failure evidence and confidence.

- `NotReproducible`
- `ReproductionBudget`
- `ArtifactUnavailable`

Report the specific limiting field or missing capability and preserve safe status/evidence. A transient failure is retryable only at a documented idempotent boundary. Revalidate permissions before retries and reconcile uncertain effects before repeating writes.

## Source layout

Keep the master specification's module ownership and move a module only with an approved boundary change.

```text
crates/debugging/src/
├── lib.rs
├── error.rs
├── session.rs
├── diagnostic.rs
├── reproduction.rs
├── breakpoint.rs
├── stack_trace.rs
├── variable.rs
├── execution_trace.rs
├── root_cause.rs
├── hypothesis.rs
├── repair.rs
├── validation.rs
├── replay.rs
├── adapters/
│   ├── mod.rs
│   ├── dap.rs
│   ├── gdb.rs
│   └── lldb.rs
└── reporting.rs
```

## Integration and evidence ownership

The composed caller supplies a qualified redacted failure envelope for an owned local synthetic application fixture. Bind it to a sealed candidate, exact failure signature, current session scope and requested comparison. [Dependency rules](../../specifications/0100-architecture/dependency-rules.md) permit work with evidence from Compilation or Testing through the composed Verification interface. There is no direct crate dependency on those producers.

| Boundary | Owned input or observation | Consumer validation |
| --- | --- | --- |
| Terminal and the enrolled debugger | Owned process, stop event, terminal and cleanup observations | Session validates authority, target, adapter and current event generation |
| Source Analysis and diagnostic normalization | Scoped source mapping and versioned failure signature | Reproduction checks exact candidate, comparable inputs and signature completeness |
| Hypothesis and cause assessment | Pinned prediction, discriminating observations and alternatives | Reporting preserves evidence scope and conflicts |
| Engineering composition | Immutable proposed patch and eventual reviewed candidate | Repair proposes a scope-bound patch and review checks exact candidate and preimages |
| Verification composition | Qualified baseline, candidate and mandatory regression evidence | Repair validation checks candidate, comparison policy, fixture and required case revisions |

A comparable completed run without the original failure is NotReproduced. Missing dependencies, mismatched input, partial observation or an unavailable adapter is Inconclusive. A demonstrated mechanism requires qualified controlled evidence that addresses the declared alternatives. Repair validation needs a qualified baseline reproduction and matching candidate and regression evidence to support resolution. [Reporting](specifications/modules/reporting.md) retains these claims and cleanup obligations independently.

## Durable state, cancellation and portability

[Session](specifications/modules/session.md) journals each attempt identity and charge under one revision check. Resolve the attempt cap and deadline using the existing [budget keys](../../contracts/resources/budget-keys.json). Fence new claims on expiry, cancellation or revocation. Once a target effect may have occurred, the original supervisor owns reconciliation. Treat a stopped snapshot and a closed session as distinct facts. The old snapshot cannot authorize a new inspection. Preserve safe failure evidence if redaction, comparison or collection cannot complete.

Bind debugger and decoder editions, supported target ABI, source mapping, and observation format to the plan. A changed edition requires compatible qualified evidence or a fresh authorized comparison. Redact structured and fallback fields before model, audit or human disclosure. Keep immutable evidence and versioned report projections readable only under their own authorization. Benchmarks for capture and report costs require measured supported fixtures.

## Implementation order and review evidence

1. Implement scoped diagnostic and session records, authority fences and resource accounting.
2. Wire supervised local reproduction, bounded typed observations and original-intent settlement.
3. Implement hypothesis and cause evidence assessment, then proposal and exact-candidate validation through the owning ports.
4. Verify supported adapter profiles, redaction and offline behavior before claiming runtime readiness.

| Acceptance scenario | Required evidence |
| --- | --- |
| Compare a reproduced failure, a complete comparable run without the failure and a dependency outage | [Reproduction T01](specifications/modules/reproduction.md), immutable attempts and three distinct scoped dispositions |
| Supply an incomplete diagnostic and a synthetic canary | [Diagnostic T01 and T02](specifications/modules/diagnostic.md), explicit unknown or blocked evidence and no canary disclosure |
| Lose an acknowledgement and expire the session with an unsettled attempt | [Session T01](specifications/modules/session.md), original obligation, zero new launches and verified supervised settlement before reuse |
| Supply a candidate pass without reproduced baseline or with failed mandatory regression | [Validation T01](specifications/modules/validation.md), reported qualification limits and no supported resolution |

D5 remains pending on compiled evidence and session interfaces, native adapter qualification, mapped fixture results and independent review.

## Planned source-file contracts

Every planned source file has a candidate contract with an existing acceptance mapping in the [requirements map](../../contracts/requirements/modules/debugging.json). Debugger adapters, compiled ports, native observation and independent review remain open. The map still needs 16 additional acceptance IDs defined in the module contracts.

- [`lib.rs`](specifications/modules/lib.md)
- [`error.rs`](specifications/modules/error.md)
- [`session.rs`](specifications/modules/session.md)
- [`diagnostic.rs`](specifications/modules/diagnostic.md)
- [`reproduction.rs`](specifications/modules/reproduction.md)
- [`breakpoint.rs`](specifications/modules/breakpoint.md)
- [`stack_trace.rs`](specifications/modules/stack_trace.md)
- [`variable.rs`](specifications/modules/variable.md)
- [`execution_trace.rs`](specifications/modules/execution_trace.md)
- [`root_cause.rs`](specifications/modules/root_cause.md)
- [`hypothesis.rs`](specifications/modules/hypothesis.md)
- [`repair.rs`](specifications/modules/repair.md)
- [`validation.rs`](specifications/modules/validation.md)
- [`replay.rs`](specifications/modules/replay.md)
- [`adapters/mod.rs`](specifications/modules/adapters/mod.md)
- [`adapters/dap.rs`](specifications/modules/adapters/dap.md)
- [`adapters/gdb.rs`](specifications/modules/adapters/gdb.md)
- [`adapters/lldb.rs`](specifications/modules/adapters/lldb.md)
- [`reporting.rs`](specifications/modules/reporting.md)
