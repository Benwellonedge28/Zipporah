# Testing crate design

**Contract version** 1.2 candidate. Master design §35. Planned implementation.

## Responsibility and dependencies

Select test adapter, run pinned tests with explicit seed/environment, classify every result, normalize report and preserve raw evidence. Require designated suites.

First-party dependencies: [foundation](../foundation/DESIGN.md), [terminal](../terminal/DESIGN.md), [compilation](../compilation/DESIGN.md), [verification](../verification/DESIGN.md)

- [Testing](../../specifications/1900-testing/testing.md)
- [Implementation interfaces](specifications/implementation-interfaces.md)
- [Cross-module conformance](specifications/cross-module-conformance.md)
- [Durable records](specifications/durable-records.md)
- [Platform qualification](specifications/platform-qualification.md)

## API and data

The operation names below define the crate boundary. Put typed requests, results and record definitions in the modules shown under Source layout. The caller supplies validated identifiers and a deadline where execution can block. Return a typed result. Accept cancellation for long operations and preserve an outcome when cancellation arrives after a durable commit.

- `discover(snapshot)`
- `run(plan)`
- `parse(report)`
- `compare_baseline(results)`

Record families: TestCaseId, TestPlan, TestResult, flake history and raw report artifact. Encode durable records versioned at the storage boundary. Use immutable digest references for payloads and revision-checked writes for mutable state. Bare integers crossing a boundary must have explicit units.

### Primary typed interface

The following Rust-shaped pseudocode sketches the public boundary. Compile the full signatures and type definitions during implementation. `Result<T>` represents the crate's typed result and adapter handles remain opaque.

- `TestPlan { candidate, suite_ids, seed, environment_digest, isolation }`
- `TestOutcome { case_id, attempt, status, elapsed_ms, report_ref }`

- `run(plan: TestPlan, cancel: Cancellation) -> Result<TestObservations>`

The [execution boundary](specifications/modules/execution.md) records actual runner observations. [Results](specifications/modules/results.md) retains every attempt. [Flake classification](specifications/modules/flaky_detection.md) and [coverage](specifications/modules/coverage.md) contribute evidence under separate declared gates.

## Failure, safety and resource limits

No success for missing/empty expected reports. Retry flakes only under policy, preserving failed attempts. Coverage is separate from correctness.

- `RunnerMissing`
- `ReportInvalid`
- `TestFailed`
- `CoverageUnavailable`

Report the specific limiting field or missing capability and preserve safe status/evidence. A transient failure is retryable only at a documented idempotent boundary. Revalidate permissions before retries and reconcile uncertain effects before repeating writes.

## Source layout

Keep the master specification's module ownership and move a module only with an approved boundary change.

```text
crates/testing/src/
├── lib.rs
├── error.rs
├── discovery.rs
├── test_case.rs
├── test_suite.rs
├── generation.rs
├── execution.rs
├── fixtures.rs
├── isolation.rs
├── assertions.rs
├── coverage.rs
├── results.rs
├── regression.rs
├── property_based.rs
├── mutation.rs
├── fuzzing.rs
├── integration.rs
├── end_to_end.rs
├── performance.rs
├── security.rs
├── flaky_detection.rs
└── reporting.rs
```

## Integration and evidence ownership

Discovery takes an exact candidate and qualified runner binding. [Suite composition](specifications/modules/test_suite.md) fixes case revisions, prerequisite order and mandatory reports. The caller pins a seed, runner and parser editions, target, environment, isolation and resolved budgets before admitting execution. Build-derived inputs carry the verified candidate and manifest binding from [Compilation](../compilation/DESIGN.md). A cache reuse reference alone cannot qualify a test result.

| Boundary | Owned input or observation | Consumer validation |
| --- | --- | --- |
| Discovery and suites | Case definitions, fixture requirements and complete scoped inventory | Plan rejects duplicate identities, unresolved mandatory inputs and cycles |
| Compilation | Qualified build artifact and target provenance when used | Testing checks exact candidate, toolchain, target and manifest before materialization |
| Execution and Terminal | Original launch intent, runner disposition and settlement | Results checks exact case and attempt identity against the owning receipts |
| Results and reporting | Immutable case observations and redacted scoped summary | Assessment verifies the complete mandatory report and independently scoped assertions |
| Verification | Requirement-level acceptance against the sealed candidate and plan | Testing submits scoped observations through the injected interface defined by the [dependency rules](../../specifications/0100-architecture/dependency-rules.md) |

A mandatory case passes only after successful execution, required qualified assertions, a matched complete report and settled cleanup. A verified failure remains visible alongside missing or malformed report evidence. Required skip, timeout or unresolved outcome cannot satisfy an applicable mandatory gate. A qualified pass after retry preserves the earlier failure and its stability implications. Coverage, performance and defensive control observations supply their own metrics and policy-bound evidence.

## Durable state, cancellation and portability

Persist the attempt intent before dispatch and record results under candidate tree, case revision and attempt identity. Use the owning journal to reconcile native receipts after loss of contact. Keep settlement and runner classification separate. Fence cancelled admissions. Once dispatch is possible, request stop from Terminal and retain the original outstanding obligation until reconciled. A retry receives a fresh attempt only after original settlement and fresh checks against current policy and budget.

Use versioned runner, parser and result bindings. Compatible runners or parser editions require a reviewed equivalence rule before comparison. A fixture must fit the supported target, resources, and isolation proof to be runnable. Redact report fields at the disclosure boundary. Report missing or partial observations with their exact evidence scope and limiting resource. No runtime-specific counts or timeouts override resolved policy.

## Implementation order and review evidence

1. Implement stable case identities, scoped discovery and plan validation.
2. Wire fixture staging, isolation admission, Terminal execution and result reconciliation.
3. Implement acceptance and reporting projections, then integrate qualified regression and stability evidence.
4. Verify runner and report editions against native supported profiles before making runtime claims.

| Acceptance scenario | Required evidence |
| --- | --- |
| Runner exits successfully with empty or malformed mandatory report | [Execution T02](specifications/modules/execution.md) and [Error T01](specifications/modules/error.md), runner receipt, report disposition and blocked pass gate |
| Distinguish explicit skip from verified timeout | [Results](specifications/modules/results.md) outcome record, deterministic fixture and corresponding scoped observation for each disposition |
| Retry an observed failure successfully and replay a receipt | [Results T01](specifications/modules/results.md) and [Flaky detection T02](specifications/modules/flaky_detection.md), both attempt identities, one counted receipt per attempt and separately evaluated stability |

D5 remains pending on compiled runner interfaces and report codecs, supported-profile qualification, mapped test evidence and independent review. Sample and resource criteria for performance measurement require approved measured fixtures.

## Planned source-file contracts

Every planned source file has a candidate contract with an existing acceptance mapping in the [requirements map](../../contracts/requirements/modules/testing.json). Runner qualification, report codecs, compiled ports and independent review remain open. The map still needs 19 additional acceptance IDs defined in the module contracts.

- [`lib.rs`](specifications/modules/lib.md)
- [`error.rs`](specifications/modules/error.md)
- [`discovery.rs`](specifications/modules/discovery.md)
- [`test_case.rs`](specifications/modules/test_case.md)
- [`test_suite.rs`](specifications/modules/test_suite.md)
- [`generation.rs`](specifications/modules/generation.md)
- [`execution.rs`](specifications/modules/execution.md)
- [`fixtures.rs`](specifications/modules/fixtures.md)
- [`isolation.rs`](specifications/modules/isolation.md)
- [`assertions.rs`](specifications/modules/assertions.md)
- [`coverage.rs`](specifications/modules/coverage.md)
- [`results.rs`](specifications/modules/results.md)
- [`regression.rs`](specifications/modules/regression.md)
- [`property_based.rs`](specifications/modules/property_based.md)
- [`mutation.rs`](specifications/modules/mutation.md)
- [`fuzzing.rs`](specifications/modules/fuzzing.md)
- [`integration.rs`](specifications/modules/integration.md)
- [`end_to_end.rs`](specifications/modules/end_to_end.md)
- [`performance.rs`](specifications/modules/performance.md)
- [`security.rs`](specifications/modules/security.md)
- [`flaky_detection.rs`](specifications/modules/flaky_detection.md)
- [`reporting.rs`](specifications/modules/reporting.md)
