# Signed transfer rehearsal

Run `sh check.sh` on Linux with rustc, rustfmt, OpenSSL 3, sha256sum and timeout. Two fresh Ed25519 key pairs exist only inside the temporary run directory. Separate invocations of the compiled fixture stage and resume an eight-byte artifact. No network is required.

The reference checks selected conditions from c8230dd under crates/distributed/specifications/modules.

- identity.md covers worker key, channel and task binding, exact expiry and nonce reuse after process exit.
- security.md covers the permitted node, public class, destination and live grant. Sent bytes are counted at a simulated handoff. Revocation is injected before that handoff.
- artifact_transfer.md covers offsets, lengths, chunk digests, a damaged prefix and a wrong tail. A separate test injects a corrupt pending file directly into the final publication check. A valid retry reads back staged data before same-directory promotion.

The trusted fixture pins the expected artifact and worker public keys locally. The signing format is private to this test. Channel and time inputs are synthetic. A single writer owns a private directory. Concurrent mutation, abrupt power loss, production trust provisioning, transport authentication and multi-host failover remain outside scope.
