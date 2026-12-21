# Signed transfer rehearsal

Run `sh check.sh` on Linux with rustc, rustfmt, OpenSSL 3, sha256sum and timeout. Two fresh Ed25519 key pairs exist only inside the temporary run directory. Three invocations of the compiled fixture stage and resume an eight-byte artifact. No network is required.

The reference checks selected conditions from c8230dd under crates/distributed/specifications/modules.

- identity.md covers worker key, channel and task binding, exact expiry and nonce reuse after process exit.
- security.md covers the permitted node, public class, destination and live grant. Sent bytes are counted at a simulated handoff. Revocation is injected before that handoff.
- artifact_transfer.md covers offsets, lengths, chunk digests, a damaged prefix and a wrong tail. A separate test injects a corrupt pending file directly into the final publication check. A valid retry reads back staged data before same-directory promotion.

The trusted fixture pins the expected artifact and worker public keys locally. The signing format is private to this test. Channel and time inputs are synthetic. A single writer owns a private directory. Concurrent mutation, abrupt power loss, production trust provisioning and multi-host failover remain outside scope.

## Review and additional checks

A separate agent reviewed the transfer fixture at 3b64cdc. Its restart path could panic on an existing pending file. The updated check forces exit 42 after sync, before rename. On startup the exclusive lock holder removes uncommitted bytes. The test checks that the original prefix survives, the old nonce fails and a fresh proof permits completion. Signed fields include tenant, locality, byte allowance and grant revision. The final send rechecks the grant. Wrong tails return RemoteResultInvalid.

Use Rust 1.89+, Python 3.11+ with OpenSSL 3 and the tools above. Run sh check.sh for all offline tests. The failover actor is a child entry point invoked by fenced_recovery. Each coordinator process uses the same locked local directory. Synthetic teardown evidence allows a replacement after fencing. Two duplicate results race for one publication. This assumes a single authoritative disk and does not test replicated consensus.

The Python interoperability harness exercises crates/networking/specifications/modules/tls.md with ephemeral client and server certificates and TLS 1.3. Run ZIP_TEST_TCP=1 python3 tls_test.py to relay encrypted records over IPv4 loopback. The default uses memory. The test protocol and trust root are local fixtures. The integrated transfer check is described below. No production credentials are used. This review covers a subset of the contracts and carries no D5 signoff.

## Signed transfer over mutual TLS

The extension to c7c9d09 adds the signed resume scenario. Run sh check.sh for the offline suite or ZIP_TEST_TCP=1 python3 tls_test.py for the suite with TLS over localhost. Both commands need rustc on PATH. Each chunk uses a new TLS 1.3 session and, in TCP mode, a new loopback connection. The owner supplies an eight-byte random challenge. The worker signs the challenge, offset, fixture manifest and grant fields using its temporary Ed25519 certificate key. The owner extracts the public key from the verified client certificate and checks the signature before returning data. A duplicate authorization must return no bytes. The receiver checks the decrypted chunk and staged content before publication.

The test uses isolated owner and worker directories on one machine. A negative case changes plaintext before TLS encryption to test artifact integrity independently of transport integrity. The manifest, policy and clock remain fixture inputs. The test uses a shared harness, fixed framing and temporary keys. It does not qualify production key management, independently deployed services or multi-host recovery.

## Worker credential rotation

Base 4c4cf9a. Selected requirements come from crates/identity/specifications/modules/service.md and crates/security/specifications/modules/secrets/rotation.md. The fixture models one stable service with two enrolled public keys, a same-name unenrolled credential and a terminal revoked state. A private directory lock serializes authorization and expected-generation updates. Each transition syncs its staged reference and replaces the active reference atomically. No private key enters the roster.

The signed transfer test exits the activation subprocess before rename and after directory sync. It verifies the old generation can finish the first chunk before activation. After activation, requests signed with the previous key receive zero bytes even when the TLS name still matches. The new key resumes the same artifact. Revocation after signing but before authorization prevents release. TLS trust validation and application authorization are separate steps. These tests do not invalidate the certificate at the CA.

The competing activation check races two local processes 32 times against a reset fixture. Exactly one update from generation 1 can commit. A losing generation-specific revocation is stale. The caller now explicitly follows up with an authorized service-wide revocation. Tests assume pre-enrolled keys and a trusted local disk. Production provider recovery, credential provisioning, distributed revocation propagation, and revocation between authorization and network write remain unqualified.

## Provider response loss

At base 6752582 the additional ZIP-SECURITY-SECRETS-ROTATION-T01 scenario models a single trusted provider, service A and one transition. The provider is a separate process with its own private local directory. Its durable record stands for a verified status lookup. The process exits with code 45 after writing that record. Only public key digests and identifiers appear in the intent.

While an intent is outstanding the fixture conservatively blocks both keys. Unknown status, conflicting evidence and direct activation cannot bypass that fence. Recovery compares the exact intent, handles process exits before and after local activation, and checks for intervening revocation. The tests compare provider record identity, content and modification time after replay. They do not qualify a live provider API, malicious storage, repeated rotation cycles or machine power loss.

The 32 competing activation trials explicitly invoke service-wide revocation after the initial race. The test assumes continuing authority to revoke the entire service. Automatic delivery of a missed revocation across machines remains untested.

Run sh check.sh for offline tests. Run ZIP_TEST_TCP=1 python3 tls_test.py for the ten checks with loopback transport enabled. Provider and activation tests use the filesystem in both modes.

## Final authorization at TLS handoff

Review of 806bfb4 found that a successful authorization could outlive the worker generation before the TLS record was written. The Linux test harness now acquires the same directory lock as the Rust roster, checks the active peer key and absence of a pending rotation, and holds that lock through the in-memory TLS write. Network delivery runs outside the lock. The test injects rotation and revocation after authorization and requires zero queued ciphertext for the rejected payload. It also checks that the verified prefix remains available for the replacement key. This models one local authority with a fixed grant. A production transport must enforce the same ordering against its live authority.
