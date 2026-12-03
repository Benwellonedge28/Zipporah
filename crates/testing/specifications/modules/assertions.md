# Typed assertion outcomes

**ZIP-TESTING-ASSERTIONS-001 · v1.3 · Owner:** Testing maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/testing/src/assertions.rs`

## Boundary and inputs

Define a typed assertion with observed and expected operands, comparator edition, required units and declared tolerance. Bind the operands to exact candidate and fixture. Distinguish verified mismatch from missing or malformed evidence. An exception to strict equality exists only where the test plan explicitly defines it.

## Behavior and failure handling

Validate comparator type and units before evaluating. Do not turn unknown values into zeros or coerce incomparable kinds. Preserve a scoped redacted difference and bounded evidence reference. A result without a qualified observation cannot qualify an assertion.

## Comparator contract

Pin the assertion identity and definition edition, expected operand, observed input binding, comparator and unit. Validate the expected definition during plan preparation and the observation during assessment. Exact equality uses the declared type. For a numeric tolerance, require an explicit unit, arithmetic domain and inclusive or exclusive boundary. Reject ambiguous conversions, unrepresentable arithmetic and nonfinite operands unless the comparator defines their treatment.

Return Passed for a qualified match, Failed for a qualified mismatch, and Blocked for unavailable or incomparable evidence. A malformed comparator declaration is a plan error. Bind the result to the observed attempt and emit a bounded redacted difference. [Results](results.md) combines the verdict with report and execution qualification.

## Review evidence pending

Before D5, the owning maintainers need implementation fixtures for comparator domains, boundary arithmetic and evidence redaction and independent review against a pinned revision. See [Specification validation](../../../../DOCUMENTATION_VALIDATION.md).

## Acceptance fixture definitions

Use isolated synthetic adapters and scoped local data for these cases. Capture the planned binding, owning receipt or verified absence, and cleanup disposition for each operation. Any qualified evidence must name the exact fixture and candidate used.

| Existing acceptance case | Setup and operation | Required observations |
| --- | --- | --- |
| `ZIP-TESTING-ASSERTIONS-T01` | Use expected value 10 and tolerance 2 in one declared unit. Observe 10, 13, 10 in an incompatible unit, and no observation. | Return Passed, Failed, Blocked and Blocked. Record typed reasons and preserve allowed provenance. |
| `ZIP-TESTING-ASSERTIONS-T02` | Observe 12 under inclusive and exclusive boundary policies, then report an unrepresentable difference for the same declared arithmetic domain. | Return Passed and Failed for the boundary cases respectively. Report the unrepresentable result without qualifying a pass. |

## Acceptance

**ZIP-TESTING-ASSERTIONS-T01.** Evaluate equal, out-of-tolerance and wrong-unit values. Only the intended match passes. Confirm a missing observation remains blocked rather than assumed to satisfy the bound.

**ZIP-TESTING-ASSERTIONS-T02.** Check values exactly on the declared inclusive and exclusive boundary. Verify the verdict follows the pinned comparator, and an unrepresentable difference produces no qualified match.
