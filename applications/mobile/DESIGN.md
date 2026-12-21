# Mobile application design

**ZIP-APP-MOB-001 · v1.0 · Owner:** Mobile and identity maintainers. **Maturity:** D4 candidate for local decisions.

The default mobile product is a remote review client. `main.rs` wires an authenticated server adapter. The connection module pairs to an explicitly selected node and stores opaque credential references in the OS credential store. Dashboard and assignments modules consume the minimum authorized projection. Approval, notification and settings modules cannot perform Git or inference effects directly.

Pairing binds server identity and workspace. Reconnect negotiates API features and fetches a fresh snapshot if the durable cursor expired. Offline screens can display cached redacted status with its timestamp. Approval and revocation require an authenticated live request against current digest and policy. Pending actions are displayed as pending while outcome is unknown; never automatically retry a new authorization after a stale or unknown outcome.

Clear relevant projections on revocation, workspace switch or explicit logout. Notification previews omit private filenames, document content and credentials by default. No platform grants remote access just because a device can display a notification. Lightweight local execution is optional and needs its own qualification; there is no automatic fallback from remote observation to local execution.

Test device revocation, stale cache, connectivity loss mid-decision, mismatched server identity, and notification privacy on each supported platform. Refer to [protocol negotiation](../../specifications/2800-interoperability/interoperability.md).

## Planned source-file contracts

The entries below specify file ownership, required behavior and test cases. Local decision examples are candidates. Service qualification and independent review remain open.

- [`main.rs`](specifications/modules/main.md)

## Local decision boundary

Use the authenticated gateway and platform credential store. Bound cache size and lifetime by device policy. Revalidate the pairing epoch on reconnect and discard cached state on logout, revocation or workspace change. Preserve unresolved remote actions by request ID until status reconciliation.

The v1 examples are internal Safe Rust decisions. Numeric identities stand for validated scoped handles and digest arrays contain SHA-256 bytes. Inputs come from the named owner ports and must be admitted before entry. A boolean prerequisite is an authenticated observation in the fixture. Never accept it directly from a requester. These synchronous decisions own no persistent state or external resources. An absent prerequisite blocks action. Recheck cancellation and version before consuming any positive result. Preserve confirmed effects if cancellation races with publication.

Run each Local decision v1 Rust block in isolation with `rustc --edition 2021 --test -Dwarnings case.rs -o case` and `./case`. The expected values cover the local predicate. Execute the separate acceptance requirement against the integrated owner before claiming conformance.
