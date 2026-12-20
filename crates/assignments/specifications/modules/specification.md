# Intake definition parsing

**ZIP-ASSIGNMENTS-SPECIFICATION-001 · v1.1 · Owner:** Assignments maintainers. **Maturity:** D3 file contract draft.

**Planned source:** `crates/assignments/src/specification.rs`

## Required implementation behavior

Parse typed v1 workload description from bounded source. Check required workspace, repo/base, path/network scopes, policy and resource requirements. Retain spec digest and reject unsupported field/version before planning.

## Interface and responsibility

Bound raw input before decoding. The adapter must reject duplicates, unknown fields, malformed UTF-8 and unrecognized versions before creating the typed Input. `validate(input: Input<'_>, bound: u64) -> Result<ValidatedSpec<'_>, AssignmentError>` performs a second check on the supplied byte count. Over-budget input is BudgetUnavailable. Empty input, unsupported edition, unknown fields, absent owner or base, incorrect identifier kinds, empty or duplicate paths or effects, invalid components and missing remote destination are InvalidSpec.

Input borrows exact path and effect sets. Required digests bind instructions, policy, requirements and normalized specification. Budget is a finite value from the admitted configuration. The private validated wrapper retains those bindings and the typed owner and pinned base. No constructor issues authority or allocates a lease. The wire codec, field-presence proofs and source digest validation are separate preconditions of this typed boundary.

## Acceptance

The [executable reference](../../../../contracts/acceptance/assignments/boundaries.rs) defines the exact borrowed fields and types for this example. Run `boundaries::tests::specification` through the [Foundation harness](../../../../contracts/acceptance/foundation/check.sh). The test exercises the local decision. Verify external adapters separately.

**ZIP-ASSIGNMENTS-SPECIFICATION-T01.** Invalid scope or unknown mandatory field cannot allocate an execution lease.

Before D4, review this file against the component's owning API, error and resource contracts. Define any remaining concrete Rust types, dependencies and fixtures at their respective boundaries. Record independent design review and validation before D5.
