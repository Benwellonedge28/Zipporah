# Server gateway application design

**ZIP-APP-SRV-001 · v1.0 · Owner:** Server and identity maintainers. **Maturity:** D4 candidate for local decisions.

`main.rs` resolves a validated profile, then calls `server.rs` with socket, resource and gateway handles. `authentication.rs` verifies the principal, audience and session generation. Middleware applies bounded decode, correlation, authorization and concurrency before route dispatch. Route modules only translate versioned DTOs. Session modules own replay/revocation checks. Streaming modules emit bounded SSE subscriptions with snapshot recovery from expired cursors.

Listener binds loopback or authenticated local IPC unless explicit remote scope and secure transport were approved. Deny startup when configured isolation or TLS guarantees are unavailable. Check request size and per-principal leases before allocating or decoding the body. Parse strictly, resolve workspace and permissions, dispatch the typed operation, then map errors using [REST v1](../../documentation/api/rest-v1.md). Return a durable request/effect receipt before advertising authoritative progress.

On shutdown stop accepting, signal streams, drain only until a configured deadline, then cancel and reconcile without losing committed command state. Duplicate request IDs with unequal inputs conflict. Metrics exclude raw credentials and request bodies. Tests cover unauthorized paths, exact payload limits, stale approvals, lost acknowledgements, SSE reconnect and shutdown while requests remain pending.

## Planned source-file contracts

The entries below specify file ownership, required behavior and test cases. Local decision examples are candidates. Service qualification and independent review remain open.

- [`main.rs`](specifications/modules/main.md)
- [`server.rs`](specifications/modules/server.md)
- [`authentication.rs`](specifications/modules/authentication.md)

## Local decision boundary

The supervisor resolves validated transport and admission limits before binding. Revalidate authorization and generation at submission. Pin the request digest to its stable workspace identity, commit the receipt before reply and retain pending results for reconciliation. Release slots during bounded shutdown and reject further intake.

The v1 examples are internal Safe Rust decisions. Numeric identities stand for validated scoped handles and digest arrays contain SHA-256 bytes. Inputs come from the named owner ports and must be admitted before entry. A boolean prerequisite is an authenticated observation in the fixture. Never accept it directly from a requester. These synchronous decisions own no persistent state or external resources. An absent prerequisite blocks action. Recheck cancellation and version before consuming any positive result. Preserve confirmed effects if cancellation races with publication.

Run each Local decision v1 Rust block in isolation with `rustc --edition 2021 --test -Dwarnings case.rs -o case` and `./case`. The expected values cover the local predicate. Execute the separate acceptance requirement against the integrated owner before claiming conformance.
