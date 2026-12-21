# Scoped chat template rendering

**ZIP-MODELS-TOKENIZATION-CHAT-TEMPLATE-001 · v1.0 · Owner:** Models maintainers. **Maturity:** D4 candidate for the decision below. Integration and independent review remain open.

**Planned source:** `crates/models/src/tokenization/chat_template.rs`

## Required implementation behavior

Pin template and tokenizer, render approved roles with escaped untrusted content and account exact token overhead. Do not execute arbitrary template code.

## Decision and ownership

Use a fixed declarative role table. Encode message data with special-token recognition disabled and insert reserved delimiters only from the approved template. Count the final rendered token stream before dispatch.

Apply the [component decision rules](../../../DESIGN.md#decision-rules) before acting on the result. The local enum records the first matching branch. The executable examples use synthetic observations.

```rust
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Decision {
    Encode,
    Mismatch,
    Denied,
    ContextLimit,
}
pub(crate) fn render(
    template_pinned: bool,
    role_allowed: bool,
    escaped: bool,
    content_tokens: u64,
    overhead_tokens: u64,
    cap_tokens: u64,
) -> Decision {
    if !template_pinned {
        return Decision::Mismatch;
    }
    if !role_allowed || !escaped {
        return Decision::Denied;
    }
    if content_tokens
        .checked_add(overhead_tokens)
        .is_none_or(|n| n > cap_tokens)
    {
        return Decision::ContextLimit;
    }
    Decision::Encode
}
#[test]
fn check_render() {
    assert_eq!(render(true, true, true, 4, 2, 6), Decision::Encode);
    assert_eq!(render(true, true, false, 4, 2, 6), Decision::Denied);
}
```

## Acceptance

**ZIP-MODELS-TOKENIZATION-CHAT-TEMPLATE-T01.** Message data cannot become a privileged role delimiter.
