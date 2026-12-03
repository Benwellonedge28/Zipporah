# Testing implementation interfaces

**ZIP-TESTING-INTERFACES-001 · v1.0 · Owner:** Testing maintainers. **Maturity:** D4 candidate. Planned Rust interfaces.

The [crate design](../DESIGN.md) owns the Testing boundary. These handoffs connect pinned discovery and executable plans to supervised attempts, qualified observations and read-only projections. Foundation supplies shared values, Terminal owns execution, Compilation supplies qualified build artifacts where required, and Verification consumes observations through its approved injection boundary.

## Interface and type ownership

The signatures are Rust-shaped pseudocode. Module names are relative to the Testing crate. Operations accepting owned requests may consume or retain those values. Borrowed pinned views are read only for the call. Use the [Foundation cancellation interface](../../foundation/specifications/modules/cancellation.md) for `CancellationToken` and the [Rust interface standard](../../../API_STANDARD.md) for compiled adapter ports.

| Planned source | Operation and result | Validation and effects |
| --- | --- | --- |
| [discovery.rs](modules/discovery.md) | `discover(request: discovery::InventoryRequest, cancel: CancellationToken) -> Result<discovery::InventoryPage, error::TestingError>` | Read a bounded immutable candidate and qualified enumeration proof. Return a scoped page and continuation or a typed incomplete disposition. |
| [test_suite.rs](modules/test_suite.md) | `plan(request: test_suite::SuiteRequest) -> Result<test_suite::TestPlan, error::TestingError>` | Validate exact case revisions, prerequisites, fixture scope and required evidence. Return a plan without runtime effects. |
| [execution.rs](modules/execution.md) | `run(request: execution::RunRequest, cancel: CancellationToken) -> Result<execution::AttemptObservation, error::TestingError>` | Journal original intent, check current admission and hand off to Terminal. Recover ambiguous dispatch under the original identity. |
| [results.rs](modules/results.md) | `qualify(input: results::AttemptEvidence) -> Result<results::ResultSnapshot, error::TestingError>` | Match authoritative evidence and append a scoped snapshot through the owning journal. Preserve earlier observations. |
| [reporting.rs](modules/reporting.md) | `report(view: &reporting::ReportView, page: reporting::PageRequest) -> Result<reporting::ReportPage, error::TestingError>` | Return a read-only redacted projection under current disclosure authority and pinned ordering. |

## Required record shape

| Type | Required data | Construction authority |
| --- | --- | --- |
| `discovery::InventoryRequest` and `discovery::InventoryPage` | Request names candidate, adapter, query, target and ordering. Page returns exact case definitions, completion state and scoped continuation. | Discovery verifies case identity and inventory closure |
| `test_suite::SuiteRequest` and `test_suite::TestPlan` | Request names suite, candidate, selected revisions and context. Plan binds fixture digests, ordered graph, seed, runner and parser editions, isolation, budgets and required reports. | Suite planner seals the immutable plan |
| `execution::RunRequest` and `execution::AttemptObservation` | Request binds plan, attempt intent, case revisions, current authority and resource scope. Observation carries original terminal, report and cleanup evidence. | Execution journal owns intent. Terminal owns runtime receipts. |
| `results::AttemptEvidence` and `results::ResultSnapshot` | Evidence binds actual execution, normalized report, assertions and settlement. Snapshot records identity, prior snapshot and qualified outcomes. | Results validates owners and commits the projection by expected revision |
| `reporting::ReportView`, `reporting::PageRequest` and `reporting::ReportPage` | View binds candidate, cutoff, policy and filter. Request determines admitted page or verified continuation. Page returns authorized ordered records, totals and incompleteness. | Reporting cannot issue new execution observations |

Label durations in milliseconds where the contract carries elapsed time. Live deadlines use the composed clock. Fixture bytes and parsed input are bounded and untrusted until qualified. Keep report status independent of terminal outcome, and retain cleanup independently of both. Supported portability depends on isolation and runner proof. Stored result snapshots carry immutable digest references and versioned codecs.

## Effects and misuse checks

Only execution admits a launch. Result qualification reuses exact receipts, and newer owning evidence yields a new snapshot under the same attempt. A stale report cannot produce pass. Report pagination cannot merge views. Compile a downstream reader without starting services and a negative probe attempting to construct a trusted result from raw text. See [cross-module conformance](cross-module-conformance.md) for lifecycle evidence. Full type definitions, compiled adapter ports and independent review remain pending.
