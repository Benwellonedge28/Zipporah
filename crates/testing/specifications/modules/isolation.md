# Qualified test sandbox

**ZIP-TESTING-ISOLATION-001 · v1.3 · Owner:** Testing maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/testing/src/isolation.rs`

## Boundary and inputs

Resolve the required test profile through composed Terminal and approved sandbox evidence. Pin allowed roots, routing and network controls, explicit environment and resource bounds. Verify installed proof before fixture code executes. Qualified test execution does not inherit host or unrelated repository permissions.

## Behavior and failure handling

Treat absent mandatory control as blocked and do not launch. Temporary paths stay within the approved fixture scope. On fault verify whole-group exit and relevant settlement before releasing resources. Distinguish containment qualification from a passing assertion.

## Control proof and settlement

Carry the attempt ID, authority epoch, allocated root identity, approved profile edition and resource envelope in the request to Terminal. Compare the observed control proof to every mandatory profile requirement before launch. Explicitly record unsupported target controls, mismatch and missing evidence. Any of these blocks admission for the affected profile.

Terminal owns launch, group exit and installed-control observations. The sandbox and resource owners establish teardown and release receipts through their assigned boundaries. On cancellation after possible launch retain the original owner and reconcile descendant exit, staged objects and required cleanup before [execution](execution.md) can treat the attempt as settled. A supported alternative profile needs a separately reviewed plan and its own proof.

## Bound installed proof and teardown

A qualified proof names the exact attempt intent, authority epoch, platform, allocated root, sandbox profile revision, explicit environment and admitted limits. Compare observed controls to every mandatory entry in the approved profile. Proof from another root, stale epoch or weaker profile is ineligible. When verified control evidence is unavailable, keep the attempt blocked or unresolved according to whether dispatch is already possible.

Recheck installation immediately before the owning supervisor permits execution. Resource release is separate from receipt delivery. A stop acceptance alone cannot establish that the process group exited or that scoped resources were reclaimed. Keep every outstanding obligation under its original owner and require the current teardown proofs before root or resource reuse.

## Review evidence pending

Before D5, the owning maintainers need implementation fixtures for installed proof equivalence, descendant exit and release behavior per supported host and independent review against a pinned revision. See [Specification validation](../../../../DOCUMENTATION_VALIDATION.md).

## Acceptance fixture definitions

Use isolated synthetic inputs. Record the candidate and fixture binding, owning receipt or verified absence of effect, and any outstanding cleanup under the existing acceptance ID.

| Existing acceptance case | Setup and operation | Required observations |
| --- | --- | --- |
| `ZIP-TESTING-ISOLATION-T01` | Omit one mandatory installed-control receipt. Separately use a complete proof and retain a synthetic descendant after the owning fixture exits. | First run does not launch. The second retains teardown and root obligations pending settlement. |
| `ZIP-TESTING-ISOLATION-T02` | Replay proof from another root, then propose retry in a root with unsettled ownership. | Deny each launch and keep the root bound to the original obligation. |

## Acceptance

**ZIP-TESTING-ISOLATION-T01.** Remove a required supported sandbox observation and confirm zero launch. Execute a benign synthetic fixture under the complete profile and verify teardown stays pending when descendants remain.

**ZIP-TESTING-ISOLATION-T02.** Replay a complete proof from a different root and verify zero launch. Verify a root occupied by an unsettled attempt remains unavailable to a retry.
