# Observed result model

**ZIP-TESTING-RESULTS-001 · v1.2 · Owner:** Testing maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/testing/src/results.rs`

## Boundary and inputs

Store an immutable attempt record with candidate digest, stable case ID, attempt ID, runner edition, exact status, normalized report reference and evidence scope. Distinguish Passed, Failed, TimedOut, Skipped, Blocked and Unresolved. Bind parsed results to actual observed runner receipt.

## Behavior and failure handling

Check candidate and attempt ownership before accepting. An exact receipt replay reuses the existing result. Different outcomes under the same identity conflict. A later attempt keeps its own record, and derived status cannot erase evidence of an earlier failure. Unknown external effects remain independent from assertion status.

## Record and acceptance gate

Key records by candidate tree, case ID, case revision, and attempt ID assigned before dispatch. Commit runner identity, actual process disposition, report qualification, containment/cleanup evidence and independently scoped assertion verdict. A receipt replay with the same key and evidence returns the existing record. Different accepted evidence under the same key is a conflict. Unknown dispatch is a pending obligation and cannot be collapsed into an assertion result.

| Observed condition | Case treatment |
| --- | --- |
| Deadline expired after verified start | TimedOut, preserving incomplete observations |
| Mandatory report missing, empty, malformed or stale | Blocked unless a verified terminal failure is already recorded |
| Runner or assertion proves failure | Failed with exact evidence and report/cleanup state |
| Qualified successful execution, matched complete report, passed required assertions and settled cleanup | Passed |
| Explicit skip | Skipped, which cannot satisfy a mandatory case |
| Execution or required cleanup cannot be reconciled | No qualifying pass, retain outstanding obligation |

Keep executed, skipped and blocked records attributable independently from flake classification. Later success does not erase earlier failure. Do not grant a retry while the prior effect is unresolved. A consumer must obtain scoped current evidence rather than relying on report text.

## Acceptance

**ZIP-TESTING-RESULTS-T01.** Record a failed attempt then a passing authorized retry. Both remain readable with separate identities. Replay the second receipt and ensure it is counted once.
