# Qualified test sandbox

**ZIP-TESTING-ISOLATION-001 · v1.2 · Owner:** Testing maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/testing/src/isolation.rs`

## Boundary and inputs

Resolve the required test profile through composed Terminal and approved sandbox evidence. Pin allowed roots, routing and network controls, explicit environment and resource bounds. Verify installed proof before fixture code executes. Qualified test execution does not inherit host or unrelated repository permissions.

## Behavior and failure handling

Treat absent mandatory control as blocked and do not launch. Temporary paths stay within the approved fixture scope. On fault verify whole-group exit and relevant settlement before releasing resources. Distinguish containment qualification from a passing assertion.

## Control proof and settlement

Carry the attempt ID, authority epoch, allocated root identity, approved profile edition and resource envelope in the request to Terminal. Compare the observed control proof to every mandatory profile requirement before launch. Explicitly record unsupported target controls, mismatch and missing evidence. Any of these blocks admission for the affected profile.

Terminal owns launch, group exit and installed-control observations. The sandbox and resource owners establish teardown and release receipts through their assigned boundaries. On cancellation after possible launch retain the original owner and reconcile descendant exit, staged objects and required cleanup before [execution](execution.md) can treat the attempt as settled. A supported alternative profile needs a separately reviewed plan and its own proof.

## Review evidence pending

Before D5, the owning maintainers need implementation fixtures for installed proof equivalence, descendant exit and release behavior per supported host and independent review against a pinned revision. See [Specification validation](../../../../DOCUMENTATION_VALIDATION.md).

## Acceptance

**ZIP-TESTING-ISOLATION-T01.** Remove a required supported sandbox observation and confirm zero launch. Execute a benign synthetic fixture under the complete profile and verify teardown stays pending when descendants remain.

**ZIP-TESTING-ISOLATION-T02.** Replay a complete proof from a different root and verify zero launch. Verify a root occupied by an unsettled attempt remains unavailable to a retry.
