# Effect scope computation

**ZIP-ASSIGNMENTS-SCOPE-001 · v1.1 · Owner:** Assignments maintainers. **Maturity:** D4 candidate for the typed decision only.

**Planned source:** `crates/assignments/src/scope.rs`

## Required implementation behavior

Compute intersection of repository identity, pinned base, allowed effects/paths/classes and destinations. Normalize both paths for renamed files. Any missing required authority denies.

## Interface and responsibility

Use `scope(layers: &[Scope<'_>], op: Operation<'_>) -> Result<(), AssignmentError>` after the repository adapter has rejected symlinks, aliases, forbidden modes and invalid content. Each layer supplies a stable repository Identifier, pinned base Digest, exact normalized paths, effect allowlist, optional destination and Markdown-only flag. Supply every mandatory layer. A caller cannot omit an unresolved layer. An operation carries the same identity and base, one effect, path, optional destination and optional rename target.

Deny an empty intersection input or wrong repository kind. Only Rename has a second path. Mismatching shape returns InvalidSpec. Push and Draft require a nonempty destination. Reject a destination on other effects. For every layer require identity, base, effect and applicable destination equality. Reject an empty segment, dot segment, parent segment, backslash, colon or NUL. Require each endpoint in every exact path set. For Markdown-only layers require the .md suffix and prohibit rename. No prefix match or implicit normalization. Return ScopeDenied for every authority failure.

Apply this test to every actual changed entry before sealing and again against current policy at effect claim. A pass cannot substitute for checking full diff closure or the separately governed push and draft destinations. An empty changed set cannot justify a remote effect.

## Acceptance

The [executable reference](../../../../contracts/acceptance/assignments/boundaries.rs) defines the exact borrowed fields and types for this example. Run `boundaries::tests::paths` through the [Foundation harness](../../../../contracts/acceptance/foundation/check.sh). The test exercises the local decision. Verify external adapters separately.

**ZIP-ASSIGNMENTS-SCOPE-T01.** Allowlisted Markdown path cannot be renamed into an implementation path.

Independent review must verify the preconditions and calling ports. Qualification of the complete service remains open.
