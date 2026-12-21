# Inference crate design

**Contract version** 1.0. Master design §19. Planned implementation.

## Responsibility and dependencies

Verify weights and tokenizer, negotiate format and hardware, measure baseline and reserve, then load. Pin the handle during token generation and release on all exits.

First-party dependencies: [foundation](../foundation/DESIGN.md), [models](../models/DESIGN.md), [resources](../resources/DESIGN.md)

- [Inference](../../specifications/0500-inference/inference.md)

## API and data

The operation names below define the crate boundary. Put typed requests, results and record definitions in the modules shown under Source layout. The caller supplies validated identifiers and a deadline where execution can block. Return a typed result. Accept cancellation for long operations and preserve an outcome when cancellation arrives after a durable commit.

- `probe()`
- `load(manifest, lease)`
- `stream(handle, request)`
- `unload(handle)`

Record families: BackendCaps, loaded model slot, generation stream and memory estimate. Encode durable records versioned at the storage boundary. Use immutable digest references for payloads and revision-checked writes for mutable state. Bare integers crossing a boundary must have explicit units.

### Primary typed interface

The following contract uses Rust-shaped signatures. Names such as `Result<T>` refer to this crate's typed error result, and adapter-specific handles remain opaque to callers.

- `LoadRequest { manifest_digest, backend, device, lease_id }`
- `ModelHandle { backend_id, model_digest, device_id, generation }`
- `BackendCaps { formats, devices, max_context_tokens }`

- `load(request: LoadRequest, cancel: Cancellation) -> Result<ModelHandle>`

## Failure, safety and resource limits

Single generation slot on personal profile. Reject oversized context before allocation and cap output tokens. Report format or device gaps explicitly.

- `UnsupportedFormat`
- `UnsupportedDevice`
- `ContextLimit`
- `OutOfMemory`

Report the specific limiting field or missing capability and preserve safe status/evidence. A transient failure is retryable only at a documented idempotent boundary. Revalidate permissions before retries and reconcile uncertain effects before repeating writes.

## Source layout

Keep the master specification's module ownership and move a module only with an approved boundary change.

```text
crates/inference/src/
├── lib.rs
├── error.rs
├── engine.rs
├── session.rs
├── request.rs
├── response.rs
├── generation.rs
├── sampling.rs
├── streaming.rs
├── batching.rs
├── cancellation.rs
├── capabilities.rs
├── backends/
│   ├── mod.rs
│   ├── candle.rs
│   ├── mistral.rs
│   ├── ollama.rs
│   ├── llama_cpp.rs
│   ├── remote.rs
│   └── native.rs
├── hardware/
│   ├── mod.rs
│   ├── cpu.rs
│   ├── gpu.rs
│   ├── npu.rs
│   └── distributed.rs
├── memory/
│   ├── mod.rs
│   ├── allocation.rs
│   ├── kv_cache.rs
│   ├── model_cache.rs
│   └── eviction.rs
├── quantization/
│   ├── mod.rs
│   ├── formats.rs
│   ├── compatibility.rs
│   └── estimation.rs
└── metrics.rs
```

## Decision rules

The engine validates a verified model pair from Models before reserving slots through Resources. Enforce `inference.max_loaded_generation_models` with one slot on personal and zero on minimal. Use fresh activation generations for each reload. Prepared becomes Running only after successful allocation, then Draining on cancellation, failure or end. Transition to Released only on verified cleanup. External transports are injected by composition and require separate policy approval.

Each file proposes an internal stateless decision. Scalar inputs are copied from authenticated, revision-consistent observations. Counts and epochs are unsigned integers. Byte, token and millisecond quantities carry unit suffixes. Never accept caller-supplied approval flags as evidence. Missing mandatory observations deny admission. Resolve finite profile, policy and backend bounds before entry and take the tightest limit. Reject overflow before charging. Each function takes constant time and space with no external calls. Account for parsing and scans separately under caller limits.

The caller owns handles and checks cancellation before work and before publication. Recheck authority and expected revision under the owner's serialization fence. Discard stale decisions and keep external calls outside locks. Precommit failures drop private scratch. Preserve any confirmed receipt and reconcile ambiguous effects before retry. These enums are internal and have no wire representation. Record only bounded reason codes and request references. Adapter qualification, persistent encoding and actual resource measurements remain separate review gates.

Compile each module’s Rust block independently with `rustc --edition 2021 --test -Dwarnings decision.rs -o decision` and run `./decision` in a disposable directory. The assertions qualify only the proposed branch behavior. Exercise the integration scenarios below against the actual owner before release.

## Implementation and acceptance

Implement value types and validation first. Wire the successful path through its typed interface and dependency ports. Add failure and cancellation handling before promoting the feature. Then verify this crate's contract with deterministic and negative fixtures.

Test mismatched tokenizer, bounded cancellation and controlled CPU fallback.

## Planned source-file contracts

The entries below specify file ownership, required behavior and test cases. They propose executable local decisions. Independent review and integration evidence remain open.

- [`lib.rs`](specifications/modules/lib.md)
- [`error.rs`](specifications/modules/error.md)
- [`engine.rs`](specifications/modules/engine.md)
- [`session.rs`](specifications/modules/session.md)
- [`request.rs`](specifications/modules/request.md)
- [`response.rs`](specifications/modules/response.md)
- [`generation.rs`](specifications/modules/generation.md)
- [`sampling.rs`](specifications/modules/sampling.md)
- [`streaming.rs`](specifications/modules/streaming.md)
- [`batching.rs`](specifications/modules/batching.md)
- [`cancellation.rs`](specifications/modules/cancellation.md)
- [`capabilities.rs`](specifications/modules/capabilities.md)
- [`backends/mod.rs`](specifications/modules/backends/mod.md)
- [`backends/candle.rs`](specifications/modules/backends/candle.md)
- [`backends/mistral.rs`](specifications/modules/backends/mistral.md)
- [`backends/ollama.rs`](specifications/modules/backends/ollama.md)
- [`backends/llama_cpp.rs`](specifications/modules/backends/llama_cpp.md)
- [`backends/remote.rs`](specifications/modules/backends/remote.md)
- [`backends/native.rs`](specifications/modules/backends/native.md)
- [`hardware/mod.rs`](specifications/modules/hardware/mod.md)
- [`hardware/cpu.rs`](specifications/modules/hardware/cpu.md)
- [`hardware/gpu.rs`](specifications/modules/hardware/gpu.md)
- [`hardware/npu.rs`](specifications/modules/hardware/npu.md)
- [`hardware/distributed.rs`](specifications/modules/hardware/distributed.md)
- [`memory/mod.rs`](specifications/modules/memory/mod.md)
- [`memory/allocation.rs`](specifications/modules/memory/allocation.md)
- [`memory/kv_cache.rs`](specifications/modules/memory/kv_cache.md)
- [`memory/model_cache.rs`](specifications/modules/memory/model_cache.md)
- [`memory/eviction.rs`](specifications/modules/memory/eviction.md)
- [`quantization/mod.rs`](specifications/modules/quantization/mod.md)
- [`quantization/formats.rs`](specifications/modules/quantization/formats.md)
- [`quantization/compatibility.rs`](specifications/modules/quantization/compatibility.md)
- [`quantization/estimation.rs`](specifications/modules/quantization/estimation.md)
- [`metrics.rs`](specifications/modules/metrics.md)
