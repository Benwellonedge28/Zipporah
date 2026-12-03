# Qualified test sandbox

**ZIP-TESTING-ISOLATION-001 · v1.1 · Owner:** Testing maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/testing/src/isolation.rs`

## Boundary and inputs

Resolve the required test profile through composed Terminal and approved sandbox evidence. Pin allowed roots, routing and network controls, explicit environment and resource bounds. Verify installed proof before fixture code executes. Qualified test execution does not inherit host or unrelated repository permissions.

## Behavior and failure handling

Treat absent mandatory control as blocked and do not launch. Temporary paths stay within the approved fixture scope. On fault verify whole-group exit and relevant settlement before releasing resources. Distinguish containment qualification from a passing assertion.

## Acceptance

**ZIP-TESTING-ISOLATION-T01.** Remove a required supported sandbox observation and confirm zero launch. Execute a benign synthetic fixture under the complete profile and verify teardown stays pending when descendants remain.
