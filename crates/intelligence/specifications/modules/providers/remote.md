# Remote provider boundary

**ZIP-INTELLIGENCE-PROVIDERS-REMOTE-001 · v1.0 · Owner:** Intelligence maintainers. **Maturity:** D4 candidate for the internal decision. Integration and independent review remain open.

**Planned source:** `crates/intelligence/src/providers/remote.rs`

## Required implementation behavior

Verify exact destination, data disclosure policy, credentials and spend before sending. Reconcile unknown charge or effect on disconnect.

## Internal decision

Use the shared types, bounds, failure ordering and ownership rules in the [crate design](../../../DESIGN.md). The proposed module interface is

`pub(crate) trait ProvidersRemoteDecision { fn remote(&self, endpoint: Key, pinned: Key, disclosure: bool, credential: bool, spend: bool) -> core::result::Result<Key, Fault>; }`

Compare the current destination to the approved endpoint and require scoped disclosure and credential availability before sending. Absent spend reservation yields BudgetExceeded. Treat disconnect after send as unresolved usage.

## Acceptance

**ZIP-INTELLIGENCE-PROVIDERS-REMOTE-T01.** Provider URL change requires revalidation before sending context.

Change the endpoint after disclosure approval. Expect ScopeDenied and zero uploaded bytes.

Isolated predicate example for this fixture

```rust
#[test]
fn providers_remote_case() {
    let send = |endpoint: u8, grant: bool| endpoint == 1 && grant;
    assert!(!send(2, true));
}
```
