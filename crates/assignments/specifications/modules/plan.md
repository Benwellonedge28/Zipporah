# Immutable execution plan

**ZIP-ASSIGNMENTS-PLAN-001 · v1.1 · Owner:** Assignments maintainers. **Maturity:** D4 candidate for the reference boundary. Independent review remains open.

**Planned source:** `crates/assignments/src/plan.rs`

## Required implementation behavior

Compile validated spec to task graph, requirements, budgets and evidence gates. Normalize ordering and hash exact revision and inputs. Scope changes invalidate prior positive authority where required.

## Interface and responsibility

Use [dependency ordering](dependency.md) to reject cycles and unknown endpoints before encoding. Validate all requirement bindings. The plan adapter receives an immutable draft and caller-owned mutable copies of plan-local node IDs and directed edges. `plan_bytes` sorts those copies numerically and rejects duplicates, self-edges and unresolved references. The encoder repeats cycle detection defensively. Scratch contents are invalid on any error.

The proposed preimage starts with ASCII ZIP-ASG-PLAN-v1, followed by raw 16-byte IDs for assignment, owner, workspace and repository. Append SHA-256 bytes for base, instructions, policy, requirements and normalized specification in that order. Append unsigned big-endian u64 revision, budget, node count and sorted node IDs, then edge count and sorted source and target pairs. No host-size integers or debug strings enter the preimage. The normalized specification digest must already cover unit order, authority constraints, input artifacts and scope. Preserve meaningful ordering even where other sets are canonicalized.

Charge scratch before entry. A short buffer gives BudgetUnavailable. Only the returned prefix may be sent to an approved SHA-256 adapter. An encoding change needs a version and migration decision. The local test compares preimage bytes and their digests. Production digest interoperability and the canonical specification codec still need qualification.

Use at most one scratch byte per node from the output prefix before encoding. Repeatedly mark the smallest remaining node with no incoming edge from another remaining node. Failure to select a node returns InvalidSpec before encoding. This reference permits quadratic node scans with a full edge scan and binary endpoint lookup per candidate. Budget for this worst case before admission. After a complete traversal overwrite all marks with the canonical preimage. The fixture uses sha256sum to compare actual prefix digests and rejects a cycle even with an independent ready node. Reject stale manifest, policy or input bindings before dispatch and rebuild under a fresh revision when any binding changes.

## Acceptance

The [executable reference](../../../../contracts/acceptance/assignments/boundaries.rs) defines the exact borrowed fields and types for this example. Run `boundaries::tests::plan` through the [Foundation harness](../../../../contracts/acceptance/foundation/check.sh). The test exercises the local decision. Verify external adapters separately.

**ZIP-ASSIGNMENTS-PLAN-T01.** Equivalent reordered inputs produce one digest; changed dependency invalidates it.
