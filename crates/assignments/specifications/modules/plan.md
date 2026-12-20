# Immutable execution plan

**ZIP-ASSIGNMENTS-PLAN-001 · v1.1 · Owner:** Assignments maintainers. **Maturity:** D3 file contract draft.

**Planned source:** `crates/assignments/src/plan.rs`

## Required implementation behavior

Compile validated spec to task graph, requirements, budgets and evidence gates. Normalize ordering and hash exact revision and inputs. Scope changes invalidate prior positive authority where required.

## Interface and responsibility

Use [dependency ordering](dependency.md) to reject cycles and unknown endpoints before encoding. Validate all requirement bindings. The plan adapter receives an immutable draft and caller-owned mutable copies of plan-local node IDs and directed edges. `plan_bytes` sorts those copies numerically and rejects duplicates, self-edges and unresolved references. A cycle check is mandatory at the caller. Scratch contents are invalid on any error.

The proposed preimage starts with ASCII ZIP-ASG-PLAN-v1, followed by raw 16-byte IDs for assignment, owner, workspace and repository. Append SHA-256 bytes for base, instructions, policy, requirements and normalized specification in that order. Append unsigned big-endian u64 revision, budget, node count and sorted node IDs, then edge count and sorted source and target pairs. No host-size integers or debug strings enter the preimage. The normalized specification digest must already cover unit order, authority constraints, input artifacts and scope. Preserve meaningful ordering even where other sets are canonicalized.

Charge scratch before entry. A short buffer gives BudgetUnavailable. Only the returned prefix may be sent to an approved SHA-256 adapter. An encoding change needs a version and migration decision. The local test compares preimage bytes. Production digest interoperability and the canonical specification codec still need qualification.

## Acceptance

The [executable reference](../../../../contracts/acceptance/assignments/boundaries.rs) defines the exact borrowed fields and types for this example. Run `boundaries::tests::plan` through the [Foundation harness](../../../../contracts/acceptance/foundation/check.sh). The test exercises the local decision. Verify external adapters separately.

**ZIP-ASSIGNMENTS-PLAN-T01.** Equivalent reordered inputs produce one digest; changed dependency invalidates it.

Before D4, review this file against the component's owning API, error and resource contracts. Define any remaining concrete Rust types, dependencies and fixtures at their respective boundaries. Record independent design review and validation before D5.
