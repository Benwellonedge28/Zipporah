# Intake definition parsing

**ZIP-ASSIGNMENTS-SPECIFICATION-001 · v1.1 · Owner:** Assignments maintainers. **Maturity:** D4 candidate for the reference boundary. Independent review remains open.

**Planned source:** `crates/assignments/src/specification.rs`

## Required implementation behavior

Parse typed v1 workload description from bounded source. Check required workspace, repo/base, path/network scopes, policy and resource requirements. Retain spec digest and reject unsupported field/version before planning.

## Interface and responsibility

Bound raw input before decoding. The adapter must reject duplicates, unknown fields, malformed UTF-8 and unrecognized versions before creating the typed Input. `validate(input: Input<'_>, bound: u64) -> Result<ValidatedSpec<'_>, AssignmentError>` performs a second check on the supplied byte count. Over-budget input is BudgetUnavailable. Empty input, unsupported edition, unknown fields, absent owner or base, incorrect identifier kinds, empty or duplicate paths or effects, invalid components and missing remote destination are InvalidSpec.

Input borrows exact path and effect sets. Required digests bind instructions, policy, requirements and normalized specification. Budget is a finite value from the admitted configuration. The private validated wrapper retains those bindings and the typed owner and pinned base. No constructor issues authority or allocates a lease. The wire codec, field-presence proofs and source digest validation are separate preconditions of this typed boundary.

The [intake profile](../../../../contracts/acceptance/assignments/intake.rs) proposes one strict v1 representation for the fixture. Use UTF-8 with one LF after each line and no other controls. Require exactly one key=value line per field in order. Use version=1, workspace, owner and repository as lowercase hyphenated UUIDs, then base, instructions, policy and requirements as 64 lowercase hex digits each. A positive decimal u64 budget has no leading zero. Destination is a lowercase field named `destination` carrying an ASCII alphanumeric, dot, underscore or hyphen token. Reserve the single dash for local-only work. Require a real token exactly when push or draft is requested. Resolve that token against authenticated network policy before use. The `effects` value is an increasing comma-separated subset of draft, push, read, rename and write. Finish with one or more `path` lines in strictly increasing UTF-8 byte order.

Pass the raw slice, byte bound, independently pinned SHA-256 digest, fallible hash adapter and caller-owned path and effect arrays to parse. Reject exhausted arrays as BudgetUnavailable. Discard scratch on every error. Hash the complete canonical byte sequence including its final LF and require exact equality. The requirements digest references the ordered workload manifest, including artifacts, resource units and constraints. Verify that manifest separately before planning. No authority follows from a hash match. The strict test uses sha256sum as a test-only adapter.

## Acceptance

The [executable reference](../../../../contracts/acceptance/assignments/boundaries.rs) defines the exact borrowed fields and types for this example. Run `boundaries::tests::specification` through the [Foundation harness](../../../../contracts/acceptance/foundation/check.sh). The test exercises the local decision. Verify external adapters separately.

**ZIP-ASSIGNMENTS-SPECIFICATION-T01.** Invalid scope or unknown mandatory field cannot allocate an execution lease.
