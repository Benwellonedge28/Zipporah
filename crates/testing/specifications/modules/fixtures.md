# Immutable scoped fixture materialization

**ZIP-TESTING-FIXTURES-001 · v1.3 · Owner:** Testing maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/testing/src/fixtures.rs`

## Boundary and inputs

Bind each fixture to an immutable digest, declared version and schema, allowed scoped paths, data class and required auxiliary objects. Verify bytes and structure before staging into the allocated test root. Keep synthetic credentials and unrelated private material outside test evidence.

## Behavior and failure handling

Stage only approved contents under admitted count, bytes and time. Never follow unqualified fixture links. A wrong digest, unsupported required schema or stale root blocks launch. Track owned stages and cleanup through the owning scope.

## Staging and recovery

Validate manifest edition, approved path records, entry identities and content digests under admitted count and byte budgets. Reject duplicate normalized destinations and representations the qualified filesystem boundary cannot safely materialize inside the allocated root. Keep the durable stage identity bound to fixture digest, root identity and attempt before writing. Stage into its reserved scope and verify the published fixture receipt against the whole manifest before handing it to [execution](execution.md).

Cancellation or a digest mismatch leaves the incomplete stage unavailable to consumers and records cleanup with its owner. If acknowledgement is lost during publication, resolve the old stage identity and verified contents before allowing another stage. Fixture schema conversion requires a separately identified approved fixture revision with its own digest.

## Stage publication and settlement criteria

Give each planned entry an exact normalized destination and expected kind, content digest and length within the immutable fixture revision. Check all destinations against the assigned root and reject ambiguous aliases before making the fixture visible. Preserve explicit unavailable and integrity failure reasons. A path name without its qualified root identity cannot refer to this attempt's stage.

A durable stage receipt names the owning intent, target root, fixture digest, proven entry set and publication outcome. If staging succeeds but publication acknowledgement is lost, check the original receipt and exact stage contents. When effects are uncertain, preserve the staged data and deny consumer admission until settled. Cleanup runs only under the original owner after the attempt releases its references.

## Review evidence pending

Before D5, the owning maintainers need implementation fixtures for platform path validation, atomic publication and interrupted staging receipts and independent review against a pinned revision. See [Specification validation](../../../../DOCUMENTATION_VALIDATION.md).

## Acceptance fixture definitions

Use isolated synthetic inputs. Record the candidate and fixture binding, owning receipt or verified absence of effect, and any outstanding cleanup under the existing acceptance ID.

| Existing acceptance case | Setup and operation | Required observations |
| --- | --- | --- |
| `ZIP-TESTING-FIXTURES-T01` | Change one byte of a manifest-bound fixture. In another attempt add a destination missing from the approved manifest. | Both preflights deny launch and expose no unauthorized content in the test root. |
| `ZIP-TESTING-FIXTURES-T02` | Under a synthetic case-insensitive target profile, offer colliding destinations `Data` and `data`. Separately interrupt a stage before publication. | Reject colliding entries. The interrupted stage supplies no admissible fixture receipt. |

## Acceptance

**ZIP-TESTING-FIXTURES-T01.** Alter one fixture byte and add an unapproved path in separate runs. Both deny before launch and no unauthorized content reaches the test root.

**ZIP-TESTING-FIXTURES-T02.** Use two distinct manifest entries that resolve to the same destination under the admitted target rules. Verify staging is blocked. Interrupt a separate stage before publication and verify execution remains ineligible.
