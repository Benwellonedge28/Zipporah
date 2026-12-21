# Task graph prerequisites

**ZIP-ASSIGNMENTS-DEPENDENCY-001 · v1.1 · Owner:** Assignments maintainers. **Maturity:** D4 candidate for the pure decision boundary.

**Planned source:** `crates/assignments/src/dependency.rs`

## Graph and ordering

`Node(NonZeroU64)` is plan-local and ordered numerically. `Graph<'a>` borrows `nodes: &'a [(Node, NodeState)]` and `edges: &'a [(Node, Node)]` in predecessor-to-dependent direction. NodeState is Pending, Running, Blocked, Failed or Verified. Use `order<'a>(g: Graph<'_>, work: &'a mut [Node], ready: &'a mut [Node]) -> Result<Order<'a>, AssignmentError>`. The output borrows only initialized prefixes of those scratch buffers as sorted and ready slices. Both inputs must fit the admitted graph budget before entry.

Require both scratch slices to hold every node or return BudgetUnavailable. Reject an empty graph, duplicate node, unknown endpoint, self-edge or duplicate edge as InvalidSpec. Repeatedly emit the lowest numbered unscheduled node with every predecessor already emitted. An empty eligible set before exhausting the graph is a cycle. Return InvalidSpec with no usable result, even if some scratch positions were filled. A partially ordered graph never authorizes dispatch.

Readiness is evaluated on the original snapshot. Only Pending nodes with exclusively Verified predecessors enter the ready slice. A topological predecessor emitted by the sorter is not necessarily verified. Preserve relative sorted order. Callers must repeat authority, revision and lease checks at claim. No recursion or dynamic growth. For V nodes and E edges, the scan implementation uses two V-sized output buffers and at most O(V³(E+1) + E²) work. The planner must bound that work before invoking it. Abandon scratch on cancellation and never publish an unfinished order.

## Acceptance

**ZIP-ASSIGNMENTS-DEPENDENCY-T01.** Cycle, missing node and predecessor failure each reject or block correctly.

Run the `dependency` test in the [executable reference](../../../../contracts/acceptance/assignments/decisions.rs) through the [Foundation harness](../../../../contracts/acceptance/foundation/check.sh). The owner of failures is the [assignment error contract](error.md). The reference imports Foundation and mirrors only the error variants it exercises. No application dependency or service port is added.

Independent semantic review of the proposed signature, caller preconditions and negative fixtures remains open. [Assignment lifecycle](../../../../specifications/1200-assignments/assignments.md) and storage integration must be verified separately before production use.
