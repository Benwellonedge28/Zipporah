# Redacted scoped inspection

**ZIP-DEBUGGING-VARIABLE-001 · v1.1 · Owner:** Debugging maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/debugging/src/variable.rs`

## Boundary and inputs

Read typed bounded values only from the enrolled owned process scope and approved source class. Bind value identity to session, scope, frame, event and exact binary. Prefer observation methods that do not execute application code. Missing type, authorization or disclosure evidence yields withheld or unavailable.

## Behavior and failure handling

Apply redaction before serialization or modeling and avoid side-effectful evaluation. Bound depth, bytes and item count independently. Distinguish a genuine empty value from omitted data. A reference to a variable cannot reopen memory or widen process scope.

## Acceptance

**ZIP-DEBUGGING-VARIABLE-T01.** Provide a synthetic sensitive value and an inaccessible frame. Confirm both remain withheld in output and a permitted ordinary value is shown only within the authorized scope.
