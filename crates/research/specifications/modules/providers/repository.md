# Pinned repository evidence adapter

**ZIP-RESEARCH-PROVIDERS-REPOSITORY-001 · v1.0 · Owner:** Research maintainers. **Maturity:** D4 candidate for the internal decision. Integration and independent review remain open.

**Planned source:** `crates/research/src/providers/repository.rs`

## Required implementation behavior

Use immutable repository ID and commit, verify path/blob and qualify scope. Partial index remains incomplete.

## Internal decision

Use the shared types, bounds, failure ordering and ownership rules in the [crate design](../../../DESIGN.md). The proposed module interface is

`pub(crate) trait ProvidersRepositoryDecision { fn blob(&self, commit: Key, path: Key, expected: Key, observed: Option<Key>, complete: bool) -> core::result::Result<Key, Fault>; }`

Resolve the path at the pinned commit from an injected read-only source. Require complete coverage and a matching blob digest. Missing coverage yields SourceUnavailable and a mismatch yields IntegrityMismatch.

## Acceptance

**ZIP-RESEARCH-PROVIDERS-REPOSITORY-T01.** Reference to moved file in current head does not falsely prove historical citation.

Move the path at HEAD and return None at the historical commit. Expect SourceUnavailable without probing HEAD.

Isolated predicate example for this fixture

```rust
#[test]
fn providers_repository_case() {
    let blobs = [("HEAD", "new")];
    assert_eq!(blobs.iter().find(|p| p.0 == "old"), None);
}
```
