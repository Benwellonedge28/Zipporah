# Bounded debug session

**ZIP-DEBUGGING-SESSION-001 · v1.1 · Owner:** Debugging maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/debugging/src/session.rs`

## Boundary and inputs

Create a versioned scoped session bound to exact candidate, owned target, enrolled adapter, authority and effective deadline and attempt budget. Maintain current revision, outstanding intents, owned observations and terminal disposition. Match current authority before taking any new control action.

## Behavior and failure handling

On expiry or revocation close new work and notify the owning supervisor. Reconcile existing actions by original identity and require proven cleanup before releasing resources. Reading a historical session grants no target control. Stale or mismatched handle cannot bind a later attempt.

## Acceptance

**ZIP-DEBUGGING-SESSION-T01.** Expire a session between attempts with a predecessor still active. Verify no new attempt begins and resources are retained until trusted containment and usage evidence settle.
