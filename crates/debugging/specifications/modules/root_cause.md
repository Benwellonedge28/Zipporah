# Evidence-bound cause assessment

**ZIP-DEBUGGING-ROOT-CAUSE-001 · v1.1 · Owner:** Debugging maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/debugging/src/root_cause.rs`

## Boundary and inputs

Compare bounded candidate explanations using verified signatures, exact inputs, qualified trace and falsifying observations. Preserve rationale, alternative causes and scope of confidence. Distinguish correlation, demonstrated mechanism and insufficient evidence. Use deterministic ordering for equivalent evidence.

## Behavior and failure handling

A proposed or apparently effective patch cannot prove the asserted cause on its own. Qualify a cause only when comparable controlled observations support it and contradicting required evidence is resolved. Keep uncertainty visible and route unresolved claims to the owning reviewer.

## Acceptance

**ZIP-DEBUGGING-ROOT-CAUSE-T01.** Supply a passing candidate repair and two plausible competing hypotheses with no discriminating evidence. Verify no single cause is certified.
