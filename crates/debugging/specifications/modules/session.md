# Bounded debug session

**ZIP-DEBUGGING-SESSION-001 · v1.3 · Owner:** Debugging maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/debugging/src/session.rs`

## Boundary and inputs

Create a versioned scoped session bound to exact candidate, owned target, enrolled adapter, authority and effective deadline and attempt budget. Maintain current revision, outstanding intents, owned observations and terminal disposition. Match current authority before taking any new control action.

## Behavior and failure handling

On expiry or revocation close new work and notify the owning supervisor. Reconcile existing actions by original identity and require proven cleanup before releasing resources. Reading a historical session grants no target control. Stale or mismatched handle cannot bind a later attempt.

## Ownership and durable transitions

Bind a session revision to exact baseline candidate, qualified adapter, workspace, reviewed local fixture, owner and current grant. An attempt ID is unique within that session. Record charged count, outstanding intent, operation/receipt references, and the last trusted terminal disposition. The composed journal owns compare-and-swap. Terminal and the supervisor own process containment and teardown. The session owns neither native handles nor reusable grants in durable records.

Authorize and consume one attempt slot by the same expected-revision transaction that records the attempt intent, before launch. Concurrent claimants cannot spend the final slot twice. Exact replay returns the original intent. An ambiguous reply retains the charge and original identity; observation requires reconciliation, not a second launch. No second attempt in this session may dispatch while its predecessor's termination or effect remains unsettled.

Expiry, revocation or cancellation fences new claims and requests scoped cleanup for any active attempt. A successful stop notification does not verify termination. Same-domain monotonic timestamps may determine live eligibility only; after restart require fresh authorized time evidence and never reset remaining budget. Retained history supplies neither authority nor resource credit.

## Restart checkpoint and supervisor settlement

Represent the session as Open, Fenced or Closed, independently of attempt disposition. The composed owner transitions Open to Fenced on expiry, cancellation or revocation and commits the fence before admitting any new request. A Fenced session can record redacted observations and reconcile already issued intents through the owning supervisor. It transitions to Closed only after all outstanding effects and owned resource obligations settle. Duplicate closure returns the recorded closure receipt.

After restart, reopen the durable journal at its highest verified checkpoint and validate scope and revision before accepting writes. Fence prior workers before applying fresh authority or time evidence. A missing acknowledgement is recovered under the original attempt identity and committed charge. Recovery cannot restore a Fenced session to Open. Continue ordinary local reproduction only through a current eligible session. See [reproduction](reproduction.md) and the [recovery standard](../../../../RECOVERY_STANDARD.md).

## Acceptance fixture definitions

Use isolated synthetic inputs. Record the candidate and fixture binding, owning receipt or verified absence of effect, and any outstanding cleanup under the existing acceptance ID.

| Existing acceptance case | Setup and operation | Required observations |
| --- | --- | --- |
| `ZIP-DEBUGGING-SESSION-T01` | Charge the first attempt against a synthetic session's resolved cap. Hold its cleanup open, expire the session and restart with the launch acknowledgement missing. | The durable fence prevents a second launch. The original charge and owned obligations remain until trusted containment and usage receipts settle. |

## Acceptance

**ZIP-DEBUGGING-SESSION-T01.** Expire a session between attempts with a predecessor still active. Restart with the original acknowledgement unavailable. Verify no new attempt begins, the original charge remains, and resources are retained until trusted containment and usage evidence settle.
