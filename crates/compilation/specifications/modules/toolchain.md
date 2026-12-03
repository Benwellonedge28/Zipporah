# Pinned toolchain resolution

**ZIP-COMPILATION-TOOLCHAIN-001 · v1.3 · Owner:** Compilation maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/compilation/src/toolchain.rs`

## Boundary and inputs

Resolve enrolled executable and supporting component identities from exact digest, source trust and qualified version and target observations. Require each mandatory runtime, compiler and linker part used by the plan. Do not trust ambient path or use a version label as a digest.

## Behavior and failure handling

Verify the actual enrolled toolchain through the execution boundary. A missing compiler reports unavailable. Downloading or replacing components requires independent authorization and new review. Toolchain change invalidates relevant build or diagnostic evidence.

## Component resolution record

Key an immutable resolution by the enrolled source, manifest and rule editions. Each component entry identifies its role, expected byte digest, version observation and qualified availability for the plan. Resolve only approved component locations. Report Missing for absent required bytes, Integrity conflict for a mismatched digest, and Unsupported for a verified component outside the requested role or capability. Preserve all affected roles in stable manifest order.

Seal the component set only when all mandatory roles qualify. [Compiler dispatch](compiler.md) revalidates the actual opened executable binding through Terminal. [Target validation](target.md) consumes the capability evidence for the sealed set. A change to any participating component creates a different identity even if display versions match. Failed or cancelled bounded inspection yields partial evidence without a usable toolchain reference.

## Sealed component identity and capability receipts

Record a deterministic inventory of participating roles and qualified object identities. Each entry binds enrollment and source identity, immutable byte digest, role and edition of the supporting observations. Order by the manifest's canonical role and component ordering. Label capabilities by the exact component set they qualify. Unused optional capabilities are outside this resolution unless the plan relies on them.

A cached selection is eligible only if current policy still permits every required component and the qualified object identities match. A display label, file timestamp or receipt for another component cannot preserve the prior identity. Missing bytes and unsupported capabilities remain distinct from a digest mismatch. A partial, conflicted or unverified component set leaves [compiler dispatch](compiler.md) blocked without falling back to ambient executables.

## Review evidence pending

Before D5, the owning maintainers need implementation fixtures for component integrity, ABI capability evidence and revalidation across enrolled toolchains and independent review against a pinned revision. See [Specification validation](../../../../DOCUMENTATION_VALIDATION.md).

## Acceptance fixture definitions

Use isolated synthetic inputs. Record the candidate and fixture binding, owning receipt or verified absence of effect, and any outstanding cleanup under the existing acceptance ID.

| Existing acceptance case | Setup and operation | Required observations |
| --- | --- | --- |
| `ZIP-COMPILATION-TOOLCHAIN-T01` | Replace the compiler object while keeping its display version, then remove a mandatory component in a separate run. | The old seal admits neither dispatch nor cache reuse, and the missing component causes zero installs. |
| `ZIP-COMPILATION-TOOLCHAIN-T02` | Replace only the linker bytes, preserving the visible version and compiler. | The earlier component-set proof cannot qualify the replacement toolchain. |

## Acceptance

**ZIP-COMPILATION-TOOLCHAIN-T01.** Replace compiler bytes while keeping the visible version unchanged. Verify the old plan cannot dispatch or reuse cache. Remove one required component and verify no implicit install.

**ZIP-COMPILATION-TOOLCHAIN-T02.** Replace the linker alone with a synthetic same-version binary and verify previously sealed compiler and linker evidence cannot qualify the changed component set.
