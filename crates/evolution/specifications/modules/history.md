# Durable evolution lineage

**ZIP-EVOLUTION-HISTORY-001 · v1.0 · Owner:** Evolution maintainers. **Maturity:** D4 candidate for the internal decision. Integration and independent review remain open.

**Planned source:** `crates/evolution/src/history.rs`

## Required implementation behavior

Persist proposals, experiments, evaluations, approvals and actual effects by immutable digests. Preserve failures and superseded decisions.

## Internal decision

Use the shared types, bounds, failure ordering and ownership rules in the [crate design](../../DESIGN.md). The proposed module interface is

`pub(crate) trait HistoryDecision { fn append(&self, event: Key, prior: Key, head: Key, existing: Option<Key>) -> core::result::Result<bool, Fault>; }`

Bind the immutable event to its logical identity. An identical prior entry returns false for replay. A different entry under that identity yields Conflict. Otherwise require expected prior equal to head and return true for a conditional append.

## Acceptance

**ZIP-EVOLUTION-HISTORY-T01.** Old evaluation cannot be silently overwritten by new candidate note.

Attempt to replace an evaluation digest A with note B under the same identity. Expect Conflict with A retained.

Isolated predicate example for this fixture

```rust
#[test]
fn history_case() {
    let append = |prior: Option<u8>, new: u8| prior.is_none_or(|old| old == new);
    assert!(!append(Some(1), 2));
}
```
