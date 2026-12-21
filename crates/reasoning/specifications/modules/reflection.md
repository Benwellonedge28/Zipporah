# Bounded revision of proposal

**ZIP-REASONING-REFLECTION-001 · v1.0 · Owner:** Reasoning maintainers. **Maturity:** D4 candidate for the internal decision. Integration and independent review remain open.

**Planned source:** `crates/reasoning/src/reflection.rs`

## Required implementation behavior

Review prior proposal and actual evidence, update under iteration and size budgets with preserved revision lineage.

## Internal decision

Use the shared types, bounds, failure ordering and ownership rules in the [crate design](../../DESIGN.md). The proposed module interface is

`pub(crate) trait ReflectionDecision { fn revise(&self, parent: Key, next: Key, iteration: u64, cap: u64, bytes: u64) -> core::result::Result<(Key,bool), Fault>; }`

Validate revision lineage and bound the proposed serialization. At exhaustion return the parent and false to mark incomplete. Otherwise return the new revision and true. Retain prior evidence.

## Acceptance

**ZIP-REASONING-REFLECTION-T01.** Iteration exhaustion retains last candidate as incomplete.

At iteration 4 of 4 return (parent,false) and schedule no more model turns.

Isolated predicate example for this fixture

```rust
#[test]
fn reflection_case() {
    let revise = |i: u64| {
        if i < 4 {
            ("new", true)
        } else {
            ("parent", false)
        }
    };
    assert_eq!(revise(4), ("parent", false));
}
```
