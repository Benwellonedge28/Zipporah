# Stable case metadata

**ZIP-TESTING-TEST-CASE-001 · v1.3 · Owner:** Testing maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/testing/src/test_case.rs`

## Boundary and inputs

Define an immutable case with canonical ID, exact candidate or scope binding, named fixture digest, expected observable result, qualified runner class, required/optional status and declared budgets. Use reviewed case identifiers independent of enumeration order.

## Behavior and failure handling

Validate field types, fixture identity and scope before adding the case. A duplicate ID under a reviewed plan conflicts. Altered expectations or inputs require a new versioned case binding. An accepted case describes a test and issues no effect authority.

## Case identity and execution binding

The reviewed case identity has two parts: a stable caller-supplied case ID within a suite and an immutable revision digest. The revision binds the qualified fixture digest, comparator edition, expectation, runner class, required status and declared budget parameters. The plan binds the exact candidate tree, actual runner edition, scope and effective resource and deadline bounds. Reordering discovery cannot change either binding.

Validate the entire selected suite before dispatch. Reject duplicate case IDs in one plan even if the entries look equivalent. Unsupported fixture or comparator editions block required cases. An approved override may select a different case revision through a new plan. Keep the old revision available for history, but do not apply its results to the current candidate or expectation.

The module owns immutable shape validation, with no durable write or launch on construction. Run a permutation fixture and record unchanged IDs and revision references. Alter only the expected result and verify old attempt evidence is ineligible.

## Case revision evidence and qualification

Resolve case identity within the suite and scope declared by the plan. Compute the case revision from the versioned canonical definition, including explicit optional-field presence, fixture and comparator bindings, required status and declared resource parameters. Record the actual candidate, runner, parser, seed, isolation and resolved limits in the plan or execution identity. These effective values can change eligibility without changing the authored case definition.

A report maps to a case only when the attempt owner attests the exact plan and case revision. A same-name case from another suite or a prior expectation revision stays a separate observation. Reject a mandatory observation if its case binding is unavailable. [Reporting](reporting.md) reads the qualified identity and [regression](regression.md) applies its independently reviewed comparison rules.

## Acceptance fixture definitions

Use isolated synthetic inputs. Record the candidate and fixture binding, owning receipt or verified absence of effect, and any outstanding cleanup under the existing acceptance ID.

| Existing acceptance case | Setup and operation | Required observations |
| --- | --- | --- |
| `ZIP-TESTING-TEST-CASE-T01` | Register three fixture case IDs and enumerate all six orders. Insert a second definition for one ID with a changed expected value. | Permutations preserve IDs and revisions. The conflicting candidate is rejected before any run. |

## Acceptance

**ZIP-TESTING-TEST-CASE-T01.** Permute three fixtures and confirm IDs remain stable. Insert a conflicting duplicate and reject the entire suite candidate before any run.
