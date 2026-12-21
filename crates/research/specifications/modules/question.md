# Versioned research objective

**ZIP-RESEARCH-QUESTION-001 · v1.0 · Owner:** Research maintainers. **Maturity:** D4 candidate for the internal decision. Integration and independent review remain open.

**Planned source:** `crates/research/src/question.rs`

## Required implementation behavior

Bind exact question, scope, output type and privacy classification; identify unspecified decisions and uncertainty before search.

## Internal decision

Use the shared types, bounds, failure ordering and ownership rules in the [crate design](../../DESIGN.md). The proposed module interface is

`pub(crate) trait QuestionDecision { fn admit(&self, question: Key, scope: Key, format: Key, private: bool, allows_private: bool) -> core::result::Result<Key, Fault>; }`

Resolve immutable question and output schema under the selected scope. Reject wider disclosure before query construction. Require unresolved decisions in the question record.

## Acceptance

**ZIP-RESEARCH-QUESTION-T01.** Confidential question cannot be sent through approved public-only route.

Submit a private question on a public route. Expect ScopeDenied and an empty outbound queue.

Isolated predicate example for this fixture

```rust
#[test]
fn question_case() {
    let send = |private: bool, grant: bool| !private || grant;
    assert!(!send(true, false));
}
```
