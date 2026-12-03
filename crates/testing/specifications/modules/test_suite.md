# Immutable suite composition

**ZIP-TESTING-TEST-SUITE-001 · v1.3 · Owner:** Testing maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/testing/src/test_suite.rs`

## Boundary and inputs

Build a bounded test suite from exact case and fixture bindings, approved prerequisites and selected target profile. Validate unique IDs, dependency references, resource requirements and required versus optional suites. Canonicalize topological scheduling with stable tie-breaks.

## Behavior and failure handling

Reject cycles and unsupported mandatory inputs before admission. A downstream case cannot run while its required fixture or prerequisite is unresolved. Keep denied, skipped and unavailable cases visible under the original suite identity and never accept them as passes.

## Dependency ordering and execution eligibility

Pin the suite revision, selected profile and required status of every case. Resolve each prerequisite and fixture to a stable identity and exact revision. Validate references and reject cycles before producing the plan. In deterministic topological order, select the lowest canonical case identity among ready vertices. Treat dependency validation and runtime admission as separate steps.

A case becomes eligible only after its own bindings qualify and every mandatory prerequisite has a current qualified pass. Failed, skipped, blocked and unknown prerequisites leave dependents blocked with the original cause reference. Unrelated cases follow their own eligibility and budgets. A required blocked case keeps the suite ineligible for mandatory acceptance. [Execution](execution.md) owns dispatch and collection.

## Graph validation and readiness

Partition validation into structural and runtime checks. Invalid identities, absent declared dependency nodes and cycle evidence reject a suite plan. Unavailable runtime observations for known required dependencies or fixtures block only the affected readiness projection and any mandatory aggregate that needs them. Store deterministic case and dependency order so the same plan produces the same readiness decisions on replay.

Snapshot the verified predecessor observations before handing a ready case to [execution](execution.md). Recheck them at dispatch under the same plan and candidate. An unrelated optional case may proceed under its own admitted scope. If a prerequisite is optional at the suite level but explicitly mandatory for this case, the relevant edge still requires a qualified pass. Negative results never become ready because another case finished.

## Review evidence pending

Before D5, the owning maintainers need implementation fixtures for graph validation, readiness and gate propagation against the suite fixtures and independent review against a pinned revision. See [Specification validation](../../../../DOCUMENTATION_VALIDATION.md).

## Acceptance fixture definitions

Use isolated synthetic inputs. Record the candidate and fixture binding, owning receipt or verified absence of effect, and any outstanding cleanup under the existing acceptance ID.

| Existing acceptance case | Setup and operation | Required observations |
| --- | --- | --- |
| `ZIP-TESTING-TEST-SUITE-T01` | Plan one case with an unavailable required fixture and one independent eligible case. | Keep the affected mandatory gate blocked and allow the independent case under its own approved scope. |
| `ZIP-TESTING-TEST-SUITE-T02` | Permute two ready nodes, then add a prerequisite cycle and test a separate graph with an optional case on a required dependency edge. | Ready order is deterministic, the cycle prevents a plan, and the required edge still needs the optional case's verified pass. |

## Acceptance

**ZIP-TESTING-TEST-SUITE-T01.** Provide a case with an unresolved required fixture and one independent case. Deny eligibility for the affected suite gate, and preserve independent eligibility only under its reviewed plan.

**ZIP-TESTING-TEST-SUITE-T02.** Shuffle the same two ready cases and verify the same canonical order. Supply a cyclic prerequisite pair and verify no execution plan is returned for that suite. Mark an optional case as a prerequisite of a required case and verify the dependent case needs a qualified pass.
