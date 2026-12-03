# Compilation crate design

**Contract version** 1.2 candidate. Master design §34. Planned implementation.

## Responsibility and dependencies

Resolve manifest and toolchain, build in approved sandbox with structured args, capture exit and bounded diagnostics, verify output digests before cache promotion.

First-party dependencies: [foundation](../foundation/DESIGN.md), [terminal](../terminal/DESIGN.md), [resources](../resources/DESIGN.md), [repository](../repository/DESIGN.md)

- [Compilation](../../specifications/1800-compilation/compilation.md)
- [Implementation interfaces](specifications/implementation-interfaces.md)
- [Cross-module conformance](specifications/cross-module-conformance.md)
- [Durable records](specifications/durable-records.md)
- [Platform qualification](specifications/platform-qualification.md)

## API and data

The operation names below define the crate boundary. Put typed requests, results and record definitions in the modules shown under Source layout. The caller supplies validated identifiers and a deadline where execution can block. Return a typed result. Accept cancellation for long operations and preserve an outcome when cancellation arrives after a durable commit.

- `detect(snapshot)`
- `plan(target, profile)`
- `build(plan)`
- `artifacts(execution)`

Record families: BuildPlan, toolchain pin, build execution and artifact records. Encode durable records versioned at the storage boundary. Use immutable digest references for payloads and revision-checked writes for mutable state. Bare integers crossing a boundary must have explicit units.

### Primary typed interface

The following Rust-shaped pseudocode sketches the public boundary. Compile the full signatures and type definitions during implementation. `Result<T>` represents the crate's typed result and adapter handles remain opaque.

- `BuildPlan { source_revision, toolchain_digest, target, args, environment_digest, deadline }`
- `BuildObservation { status, diagnostic_ref, artifacts, toolchain_version }`

- `build(plan: BuildPlan, cancel: Cancellation) -> Result<BuildObservation>`

The [build plan](specifications/modules/build.md) pins inputs and stage expectations. [Build verification](specifications/modules/verification.md) establishes the observed stage and artifact result before a [cache entry](specifications/modules/cache.md) can be promoted. Approved local dependency evidence is the default.

## Failure, safety and resource limits

Network off by default. Cache identity includes tree, toolchain, target, features and relevant environment. Never reuse a failed or partial build.

- `ToolchainMissing`
- `UnsupportedTarget`
- `BuildFailed`
- `OutputLimit`

Report the specific limiting field or missing capability and preserve safe status/evidence. A transient failure is retryable only at a documented idempotent boundary. Revalidate permissions before retries and reconcile uncertain effects before repeating writes.

## Source layout

Keep the master specification's module ownership and move a module only with an approved boundary change.

```text
crates/compilation/src/
├── lib.rs
├── error.rs
├── compiler.rs
├── toolchain.rs
├── build.rs
├── target.rs
├── environment.rs
├── diagnostics.rs
├── artifacts.rs
├── reproducibility.rs
├── cache.rs
├── dependency_resolution.rs
├── adapters/
│   ├── mod.rs
│   ├── cargo.rs
│   ├── cmake.rs
│   ├── make.rs
│   ├── gradle.rs
│   ├── maven.rs
│   ├── npm.rs
│   ├── python.rs
│   ├── go.rs
│   ├── danga.rs
│   └── generic.rs
└── verification.rs
```

## Integration and evidence ownership

A caller supplies a sealed candidate, the exact target and a current assignment. The compilation boundary resolves supported [adapter and toolchain](specifications/modules/adapters/mod.md) bindings, [local dependency material](specifications/modules/dependency_resolution.md), controlled [environment](specifications/modules/environment.md) and required artifact rules before constructing the plan. Bind any private credential reference to the launch grant. Sensitive values never enter durable plans or cache framing.

| Boundary | Owned input or observation | Consumer validation |
| --- | --- | --- |
| Repository and enrolled input providers | Candidate tree and scoped input digests | Plan verifies candidate, scope and immutability |
| Build and compiler dispatch | Plan and attempt identities, ordered stage intent | Terminal verifies exact executable, root, request and current authority before effect |
| Terminal and Resources | Process disposition, group settlement, admitted resource use | Build records receipt ownership and checks prerequisites before the next stage |
| Artifacts and build verification | Immutable manifest, per-entry verification and build qualification | Testing and composed consumers check exact candidate, target, toolchain and manifest scope |
| Cache | Publication and retrieval under the canonical input key | Reuse requires current policy, readable verified bytes and scoped qualification |
| Reproducibility | Scoped comparison of independently dispatched accepted builds | Consumers check mode and equivalence key before using the claim |

Check mandatory stage failure first. With no verified failure, unresolved required evidence or settlement blocks qualification. Only accepted output proceeds to cache promotion. Record a promotion error independently from the qualified execution. A cache receipt supplies reuse provenance. An independent rebuild comparison requires distinct supervised dispatch evidence.

## Durable state, cancellation and portability

The composed journal commits identity, authority epoch, plan digest and stage intent before dispatch. A revision-checked write serializes transitions. Terminal owns native supervision and Resources owns admission. Release no staged resources until the required settlement receipts exist. Cancellation before dispatch fences the current intent. Cancellation after possible dispatch requests a supervised stop, retaining outstanding obligations. Resolve the original receipt after a lost acknowledgement and recheck authority before any new effect.

Charge stage output, artifact inspection and normalization to resolved resources before use. Reject unsupported containment, toolchain or target proof before dispatch. Keep stage disposition, partial diagnostics and usage distinct in telemetry. Retain the approved policy edition and bounded redacted references, including the exact build key edition. Restart imports qualified immutable observations and resolves pending intents. A change to cache framing needs an explicit key edition and compatibility review through the [cache contract](specifications/modules/cache.md). Existing records retain their original edition.

## Implementation order and review evidence

1. Implement identity, versioned codecs and validation in the boundary modules.
2. Wire the composed plan resolver, supervised stages and original-intent recovery.
3. Qualify exact artifacts and cache recovery before enabling reuse.
4. Qualify separately dispatched rebuild experiments for each enrolled toolchain and target combination in scope.

| Acceptance scenario | Required evidence |
| --- | --- |
| Change target or compiler on an otherwise identical synthetic plan | [Cache T01](specifications/modules/cache.md), exact keys and no reuse of the first candidate receipt |
| Fail compilation with prior artifact bytes already staged | [Build T01](specifications/modules/build.md) and [Verification T01](specifications/modules/verification.md), current failed stage, and no accepted manifest or cache entry |
| Lose publication acknowledgement after an accepted build | [Build T01](specifications/modules/build.md), original promotion identity and a single authoritative publication outcome |

D5 remains pending on compiled API and record codecs, native adapter and supported-target qualification, exact evidence for the mapped tests and independent review. Benchmark time and resource criteria require approved measured fixtures.

## Planned source-file contracts

Every planned source file has a candidate contract with an existing acceptance mapping in the [requirements map](../../contracts/requirements/modules/compilation.json). Concrete toolchain adapters, compiled record codecs, observed reproducibility and independent review remain open. The map still needs 21 additional acceptance IDs defined in the module contracts.

- [`lib.rs`](specifications/modules/lib.md)
- [`error.rs`](specifications/modules/error.md)
- [`compiler.rs`](specifications/modules/compiler.md)
- [`toolchain.rs`](specifications/modules/toolchain.md)
- [`build.rs`](specifications/modules/build.md)
- [`target.rs`](specifications/modules/target.md)
- [`environment.rs`](specifications/modules/environment.md)
- [`diagnostics.rs`](specifications/modules/diagnostics.md)
- [`artifacts.rs`](specifications/modules/artifacts.md)
- [`reproducibility.rs`](specifications/modules/reproducibility.md)
- [`cache.rs`](specifications/modules/cache.md)
- [`dependency_resolution.rs`](specifications/modules/dependency_resolution.md)
- [`adapters/mod.rs`](specifications/modules/adapters/mod.md)
- [`adapters/cargo.rs`](specifications/modules/adapters/cargo.md)
- [`adapters/cmake.rs`](specifications/modules/adapters/cmake.md)
- [`adapters/make.rs`](specifications/modules/adapters/make.md)
- [`adapters/gradle.rs`](specifications/modules/adapters/gradle.md)
- [`adapters/maven.rs`](specifications/modules/adapters/maven.md)
- [`adapters/npm.rs`](specifications/modules/adapters/npm.md)
- [`adapters/python.rs`](specifications/modules/adapters/python.md)
- [`adapters/go.rs`](specifications/modules/adapters/go.md)
- [`adapters/danga.rs`](specifications/modules/adapters/danga.md)
- [`adapters/generic.rs`](specifications/modules/adapters/generic.md)
- [`verification.rs`](specifications/modules/verification.md)
