# Software graph semantics

**ZIP-KNOWLEDGE-DOMAINS-SOFTWARE-001 · v1.0 · Owner:** Knowledge maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/knowledge/src/domains/software.rs`

## Required implementation behavior

Model files, symbols and calls with qualified source spans and pinned analysis revision. Distinguish static from inferred relationships.

## Decision contract

Implement `fn call(&mut self, caller: &Node, callee: &Node, site: &Evidence, resolved: bool) -> Result<Edge, Fault>;` on this module's Decision trait. Import the [shared types and lifecycle](../../../DESIGN.md) from `crate::decision`. The shared admission, failure order, ownership and recovery rules apply.

Require matching analysis version, valid byte range and resolvable source identity. A dynamic target without proof retains candidate status regardless of confidence.

## Acceptance

**ZIP-KNOWLEDGE-DOMAINS-SOFTWARE-T01.** Dynamic calls do not appear as confirmed edges without evidence.

Use an indirect call from A to possible B at [3,6). Expect a candidate link and zero observed calls.

This isolated example checks one local rule. Run the complete case above against the integrated adapter before claiming acceptance.

```rust
#[test]
fn check_call() {
    let observed = |resolved: bool, witness: bool| resolved && witness;
    assert!(!observed(false, true));
}
```
