# Scoped agent client

**ZIP-SDK-AGENTS-001 · v1.0 · Owner:** Sdk maintainers. **Maturity:** D4 candidate for the local decision below. Integration and independent review remain open.

**Planned source:** `crates/sdk/src/agents.rs`

## Required implementation behavior

Provide approved list/inspect/commands with assignment, actor and grant metadata; no role-based automatic escalation.

## Local decision v1

Bind the agent command to the authenticated actor and authorized assignment. Reject before route lookup so role names cannot expand visibility.

Apply the [component boundary and evidence rules](../../DESIGN.md#local-decision-boundary) before invoking `scoped`. This example defines the internal decision signature, branch order and expected values. It uses synthetic inputs and cannot establish live service behavior.

```rust
pub(crate) fn scoped(assignment: u64, requested: u64, grant: bool) -> bool {
    grant && assignment == requested
}
#[test]
fn example() {
    assert_eq!(scoped(1, 1, true), true);
    assert_eq!(scoped(1, 2, true), false);
}
```

## Acceptance

**ZIP-SDK-AGENTS-T01.** Different assignment ID yields denial.
