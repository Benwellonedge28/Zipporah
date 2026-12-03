# Bounded debug session

**ZIP-DEBUGGING-SESSION-001 · v1.2 · Owner:** Debugging maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/debugging/src/session.rs`

## Boundary and inputs

Create a versioned scoped session bound to exact candidate, owned target, enrolled adapter, authority and effective deadline and attempt budget. Maintain current revision, outstanding intents, owned observations and terminal disposition. Match current authority before taking any new control action.

## Behavior and failure handling

On expiry or revocation close new work and notify the owning supervisor. Reconcile existing actions by original identity and require proven cleanup before releasing resources. Reading a historical session grants no target control. Stale or mismatched handle cannot bind a later attempt.

## Ownership and durable transitions

Bind a session revision to exact baseline candidate, qualified adapter, workspace, reviewed local fixture, owner and current grant. An attempt ID is unique within that session. Record charged count, outstanding intent, operation/receipt references, and the last trusted terminal disposition. The composed journal owns compare-and-swap. Terminal and the supervisor own process containment and teardown. The session owns neither native handles nor reusable grants in durable records.

Authorize and consume one attempt slot by the same expected-revision transaction that records the attempt intent, before launch. Concurrent claimants cannot spend the final slot twice. Exact replay returns the original intent. An ambiguous reply retains the charge and original identity; observation requires reconciliation, not a second launch. No second attempt in this session may dispatch while its predecessor's termination or effect remains unsettled.

Expiry, revocation or cancellation fences new claims and requests scoped cleanup for any active attempt. A successful stop notification does not verify termination. Same-domain monotonic timestamps may determine live eligibility only; after restart require fresh authorized time evidence and never reset remaining budget. Retained history supplies neither authority nor resource credit.

## Acceptance

**ZIP-DEBUGGING-SESSION-T01.** Expire a session between attempts with a predecessor still active. Verify no new attempt begins and resources are retained until trusted containment and usage evidence settle.
