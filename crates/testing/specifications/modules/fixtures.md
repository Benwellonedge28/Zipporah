# Immutable scoped fixture materialization

**ZIP-TESTING-FIXTURES-001 · v1.1 · Owner:** Testing maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/testing/src/fixtures.rs`

## Boundary and inputs

Bind each fixture to an immutable digest, declared version and schema, allowed scoped paths, data class and required auxiliary objects. Verify bytes and structure before staging into the allocated test root. Keep synthetic credentials and unrelated private material outside test evidence.

## Behavior and failure handling

Stage only approved contents under admitted count, bytes and time. Never follow unqualified fixture links. A wrong digest, unsupported required schema or stale root blocks launch. Track owned stages and cleanup through the owning scope.

## Acceptance

**ZIP-TESTING-FIXTURES-T01.** Alter one fixture byte and add an unapproved path in separate runs. Both deny before launch and no unauthorized content reaches the test root.
