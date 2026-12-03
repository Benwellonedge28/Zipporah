# Content-addressed build caching

**ZIP-COMPILATION-CACHE-001 · v1.3 · Owner:** Compilation maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/compilation/src/cache.rs`

## Boundary and inputs

Key result metadata by canonical cache format, source tree, adapter and toolchain digests, target/ABI, normalized features and arguments, exact locked dependencies and approved output-affecting environment. Treat cache namespace and reader authority separately from the key. Revocation or a scope mismatch can deny a hit.

## Behavior and failure handling

Publish only complete verified artifact manifests and accepted successful build evidence. Verify references, identity, readability and current policy at reuse. A stale, partial or rejected result is a miss or explicit integrity error. Guard promotion under expected revision and reconcile lost receipt rather than overwriting.

## Candidate v1 key format

Hash the following byte sequence with SHA-256 and represent the result as a [Foundation digest](../../../foundation/specifications/modules/types/digest.md). Begin with ASCII `zipporah:compilation:cache:v1` plus one zero byte. Append frames for these fields in order: candidate tree digest, adapter digest, toolchain digest, target, ABI, profile digest, locked-dependency digest, environment digest, artifact-rules digest, feature sequence, and argv sequence.

Each frame is an unsigned 64-bit big-endian byte length followed by that many bytes. Digest fields use canonical tagged ASCII. Target and ABI use exact UTF-8 bytes from the validated target record. For a sequence, frame a payload consisting of an unsigned 64-bit big-endian element count followed by each framed element. Sort normalized feature names by UTF-8 byte order, rejecting duplicates. Preserve argv order and use the enrolled adapter’s exact normalized argument bytes. Policy must qualify that binding across cache consumers. Secret-dependent inputs without approved nonsecret identity make the result ineligible for caching.

## Publication and recovery

The cache writer may publish only a verified immutable manifest with a qualified build receipt, current scope and compatible policy. Recheck existence and digest at reuse. Concurrent promotion of identical qualified output returns the same stored result. If matching input keys yield distinct qualified manifests, quarantine the entry and preserve both observations for review. Resolve an uncertain commit using its original promotion identity. A denied cache read must not reveal another scope’s hit status.

Change a single field at a time in a synthetic plan. Check that it changes the digest. Reorder feature input and expect equality; reorder argv and expect inequality. Verify that a failed or unsettled attempt cannot promote.

### Synthetic framing vector

Use tagged digests with 64 repetitions of the respective digit 1 through 7 for tree, adapter, toolchain, profile, dependencies, environment and artifact rules. Use target `target-a`, ABI `abi-a`, features `[z, a]` before normalization, and argv `[build, fixture]`. Expected key `sha256:94109be7ad567ae594af35f2a1a2327c72483479ffcb7771739b9fbc1cb3ec96`. This vector checks framing and hashing with placeholder inputs. It supplies no build qualification.

## Publication, quarantine and lookup races

Bind publication identity to namespace, canonical key, accepted build receipt and complete manifest digest. Persist intent before commit. The cache owner serializes the visible entry transition by expected revision. Identical promotion shares the committed entry. A different manifest under the same authorized key moves the entry to quarantined and records both qualified observations. Readers must recheck entry revision and current authority at the point of returning a reuse reference. A quarantine committed before that recheck blocks reuse.

After a lost publication response, reconcile the original intent against the authoritative entry and commit receipt. If absence is established, the owner may retry only with the same payload, current authority and the original preconditions still valid. A changed entry requires re-evaluation, with a different payload receiving a new intent only after prior settlement. Hold any owned stage until its publish or cleanup obligation settles. Neither read nor repair of a quarantined entry grants promotion authority. The canonical key and framing vector above retain the same edition.

## Acceptance fixture definitions

Use isolated synthetic inputs. Record the candidate and fixture binding, owning receipt or verified absence of effect, and any outstanding cleanup under the existing acceptance ID.

| Existing acceptance case | Setup and operation | Required observations |
| --- | --- | --- |
| `ZIP-COMPILATION-CACHE-T01` | Use the documented framing vector. Vary target, compiler digest, one feature and one environment field in separate lookups. Attempt promotion after failure and after staging damaged bytes. Then race an authorized conflicting publisher against a reader at final recheck. | Each single change misses the original entry. Invalid outputs never promote. The conflicting qualified manifests quarantine the entry and deny the reader's stale reference. |

## Acceptance

**ZIP-COMPILATION-CACHE-T01.** Change exactly one target, compiler, feature or environment input and verify a miss each time. Reject a failed build and a damaged artifact even with matching key metadata. Commit a conflicting qualified manifest while a reader holds the earlier revision. Verify the entry is quarantined and the reader cannot return the earlier entry at its final recheck.
