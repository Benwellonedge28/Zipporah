# Pinned case discovery

**ZIP-TESTING-DISCOVERY-001 · v1.3 · Owner:** Testing maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/testing/src/discovery.rs`

## Boundary and inputs

Inspect the exact pinned snapshot, selected toolchain, target and feature scope using qualified enumeration. Use a bounded deterministic traversal and expose stable case IDs or explicitly unavailable discovery. Treat repository strings and generated plan descriptions as untrusted input.

## Behavior and failure handling

Validate every discovered case binding and detect duplicate IDs or inconsistent scope. Bound pages and scopes independently. A limited scan reports a partial result and cannot satisfy a mandatory complete test inventory. No effectful test begins during discovery.

## Inventory and continuation

Bind each page to snapshot, discovery adapter edition, target, features, query and declared order. Emit qualified [case definitions](test_case.md) in stable identity order. A duplicate identity with identical content may be coalesced, while different content under one identity blocks complete inventory. Keep invalid entries as bounded diagnostics tied to their observation.

A continuation binds the same query and snapshot plus the next position under the same order. Resume only when all bindings still match. Cancellation, budget exhaustion or an unavailable provider leaves a partial inventory and a continuation only when the traversal owner can verify one. [Suite composition](test_suite.md) uses complete inventories for mandatory selections and may record partial observations without promoting them into a complete result.

## Page completeness and canonical identity

Pin the complete traversal query, candidate tree, adapter edition and exact inventory ordering at opening. Track the last accepted canonical identity and the bounded position issued by the owning enumeration adapter. Replay of the same verified page contributes once. Conflicting fields under one canonical case identity block completeness even across separate pages. A foreign page or stale cursor cannot advance the view.

Close the inventory only after authoritative exhaustion under the original query and successful evaluation of all mandatory case bindings. Return partial on cancellation or budget exhaustion without forging a cursor. An explicit complete empty inventory needs exhaustion evidence. It remains distinct from missing discovery output and cannot satisfy a plan that requires named cases.

## Review evidence pending

Before D5, the owning maintainers need implementation fixtures for stable enumeration and continuation conformance for enrolled discovery adapters and independent review against a pinned revision. See [Specification validation](../../../../DOCUMENTATION_VALIDATION.md).

## Acceptance fixture definitions

Use isolated synthetic inputs. Record the candidate and fixture binding, owning receipt or verified absence of effect, and any outstanding cleanup under the existing acceptance ID.

| Existing acceptance case | Setup and operation | Required observations |
| --- | --- | --- |
| `ZIP-TESTING-DISCOVERY-T01` | Enumerate three named synthetic cases with a two-item page budget and unchanged candidate. Resume with the original cursor. | First view is partial and final view has the same three stable IDs. Discovery launches no tests. |
| `ZIP-TESTING-DISCOVERY-T02` | Change candidate before resuming. Separately feed two case records sharing one identity but with different fixture bindings. | Reject the stale cursor and block completeness on conflicting identities. |

## Acceptance

**ZIP-TESTING-DISCOVERY-T01.** Exhaust a discovery page mid-snapshot and confirm coverage stays partial. Resume from an approved unchanged cursor and verify stable IDs without launching tests.

**ZIP-TESTING-DISCOVERY-T02.** Resume after a snapshot change and expect stale continuation. Supply two records using the same identity with different fixture bindings and verify a blocked inventory.
