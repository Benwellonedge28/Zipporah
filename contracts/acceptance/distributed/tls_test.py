"""Mutual TLS adapter checks using ephemeral credentials and in-memory records."""
import contextlib
import fcntl
import os
from pathlib import Path
import ssl
import socket
import subprocess
import tempfile
import unittest


def openssl(*args):
    subprocess.run(["openssl", *args], check=True, capture_output=True, timeout=10)


def provision():
    openssl("req", "-new", "-x509", "-newkey", "ed25519", "-nodes",
            "-subj", "/CN=Test CA", "-days", "1", "-keyout", "ca.key",
            "-addext", "basicConstraints=critical,CA:TRUE", "-out", "ca.pem")
    for name, purpose in [("owner", "serverAuth"), ("worker", "clientAuth"),
                          ("replacement", "clientAuth"), ("user", "clientAuth"), ("other", "clientAuth")]:
        label = "worker" if name in ("replacement", "user") else name
        openssl("req", "-new", "-newkey", "ed25519", "-nodes", "-subj",
                f"/CN={label}.test", "-keyout", name+".key", "-out", "request")
        Path("extensions").write_text(
            f"subjectAltName=DNS:{label}.test\nextendedKeyUsage={purpose}\n"
            "basicConstraints=critical,CA:FALSE\n")
        openssl("x509", "-req", "-in", "request", "-CA", "ca.pem", "-CAkey",
                "ca.key", "-CAcreateserial", "-extfile", "extensions",
                "-days", "1", "-out", name+".pem")


def endpoint(server, identity, protocol, trust, hostname):
    ctx = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER if server else ssl.PROTOCOL_TLS_CLIENT)
    ctx.minimum_version = ctx.maximum_version = ssl.TLSVersion.TLSv1_3
    ctx.verify_mode = ssl.CERT_REQUIRED
    if trust:
        ctx.load_verify_locations("ca.pem")
    if identity:
        ctx.load_cert_chain(identity+".pem", identity+".key")
    ctx.set_alpn_protocols([protocol])
    incoming, outgoing = ssl.MemoryBIO(), ssl.MemoryBIO()
    tls = ctx.wrap_bio(incoming, outgoing, server_side=server,
                       server_hostname=None if server else hostname)
    return tls, incoming, outgoing


class Transport(unittest.TestCase):
    def reconnect(self):
        for sock in getattr(self, "wire", None) or ():
            sock.close()
        self.wire = None
        if os.environ.get("ZIP_TEST_TCP") == "1":
            with socket.socket() as listener:
                listener.settimeout(3)
                listener.bind(("127.0.0.1", 0))
                listener.listen(1)
                client = socket.create_connection(listener.getsockname(), timeout=3)
                self.addCleanup(client.close)
                server, _ = listener.accept()
                self.addCleanup(server.close)
                server.settimeout(3)
                self.wire = (client, server)

    def relay(self, source, target, reverse=False):
        data = source.read()
        if self.wire and data:
            sender, receiver = self.wire[::-1] if reverse else self.wire
            sender.sendall(data)
            pending = len(data)
            while pending:
                chunk = receiver.recv(pending)
                if not chunk:
                    raise EOFError
                target.write(chunk)
                pending -= len(chunk)
        else:
            target.write(data)

    def exchange(self, hostname="owner.test", worker="worker", protocol="zip/1", trust=True, connect_only=False):
        self.reconnect()
        self.sent = 0
        c, ci, co = endpoint(False, worker, protocol, trust, hostname)
        s, si, so = endpoint(True, "owner", "zip/1", True, None)
        done = set()
        for _ in range(16):
            for side in (c, s):
                if side not in done:
                    try:
                        side.do_handshake()
                        done.add(side)
                    except ssl.SSLWantReadError:
                        pass
            self.relay(co, si)
            self.relay(so, ci, reverse=True)
            if len(done) == 2:
                break
        self.assertEqual(len(done), 2)
        for side in (s, c):
            self.assertEqual(side.version(), "TLSv1.3")
            if side.selected_alpn_protocol() != "zip/1":
                raise PermissionError("protocol")
        if s.getpeercert()["subjectAltName"] != (("DNS", "worker.test"),):
            raise PermissionError("worker")
        if connect_only:
            return c, ci, co, s, si, so
        self.sent = s.write(b"abcdefgh")
        self.relay(so, ci, reverse=True)
        self.assertEqual(c.read(8), b"abcdefgh")


    def test_signed_resume_rotation_and_revocation(self):
        self.signed_resume("rotate", "revoke")

    def test_credential_changes_after_authorization(self):
        self.signed_resume("late_rotate", "late_revoke")

    def signed_resume(self, rotate, revoke):
        with tempfile.TemporaryDirectory() as tmp:
            owner, worker = Path(tmp)/"owner", Path(tmp)/"worker"
            owner.mkdir()
            worker.mkdir()
            for credential, ref in [("worker","first.pub"), ("replacement","next.pub")]:
                (owner/ref).write_bytes(subprocess.check_output(
                    ["openssl", "x509", "-in", credential+".pem", "-pubkey", "-noout"],
                    timeout=4))
            (owner/"active").write_text("1")

            def activate(old, new, fault="none"):
                result = subprocess.run([BINARY, "activate", old, new, fault],
                                        cwd=owner, capture_output=True, timeout=4)
                self.assertEqual(result.returncode, {"before":43,"after":44}.get(fault, 0))
                return result.stdout.strip()

            def run(where, action, nonce, offset):
                return subprocess.check_output(
                    [BINARY, action, str(nonce), str(offset)], cwd=where, timeout=4)

            def send_if_current(session, peer, payload):
                # Linux flock shares the directory lock used by Rust File::lock.
                # Keep it through the bounded TLS write, never across network I/O.
                directory = os.open(owner, os.O_RDONLY | os.O_DIRECTORY)
                try:
                    fcntl.flock(directory, fcntl.LOCK_EX)
                    active = (owner/"active").read_text()
                    pin = {"1": "first.pub", "2": "next.pub"}.get(active)
                    if pin is None or (owner/pin).read_bytes() != peer:
                        return 0
                    try:
                        (owner/"intent").lstat()
                    except FileNotFoundError:
                        return session.write(payload)
                    return 0
                finally:
                    os.close(directory)

            def chunk(offset, fault=None, credential="worker"):
                (worker/"A.key").write_bytes(Path(credential+".key").read_bytes())
                c, ci, co, s, si, so = self.exchange(worker=credential, connect_only=True)
                # Bind the verification key to the authenticated worker certificate.
                public = subprocess.check_output(
                    ["openssl", "x509", "-inform", "DER", "-pubkey", "-noout"],
                    input=s.getpeercert(binary_form=True), timeout=4)
                for directory in (owner, worker):
                    (directory/"A.pub").write_bytes(public)
                challenge = os.urandom(8)
                s.write(challenge)
                self.relay(so, ci, reverse=True)
                nonce = int.from_bytes(c.read(8), "big")
                run(worker, "request", nonce, offset)
                signature = (worker/"sig").read_bytes()
                if fault == "signature":
                    signature = bytes([signature[0] ^ 1]) + signature[1:]
                c.write(bytes([offset]) + signature)
                self.relay(co, si)
                frame = s.read(65)
                self.assertEqual(len(frame), 65)
                (owner/"sig").write_bytes(frame[1:])
                issued = int.from_bytes(challenge, "big")
                if fault == "rotate":
                    activate("1", "2", "after")
                if fault == "revoke":
                    self.assertEqual(activate("2", "revoked"), b"activated")
                payload = run(owner, "authorize", issued, frame[0])
                if fault in ("signature", "rotate", "revoke", "inactive"):
                    self.assertEqual(payload, b"")
                    return
                self.assertEqual(len(payload), 4)
                self.assertEqual(run(owner, "authorize", issued, frame[0]), b"")
                if fault == "tail":
                    payload = payload[:-1] + b"x"
                if fault == "late_rotate":
                    self.assertEqual(activate("1", "2"), b"activated")
                if fault == "late_revoke":
                    self.assertEqual(activate("2", "revoked"), b"activated")
                count = send_if_current(s, public, payload)
                if fault in ("late_rotate", "late_revoke"):
                    self.assertEqual(count, 0)
                    self.assertEqual(so.pending, 0)
                    return
                self.assertEqual(count, len(payload))
                self.relay(so, ci, reverse=True)
                (worker/"chunk").write_bytes(c.read(4))
                return run(worker, "receive", nonce, offset).strip()

            chunk(0, "inactive", "user")
            chunk(0, "inactive", "replacement")
            chunk(0, "signature")
            activate("1", "2", "before")
            self.assertEqual((owner/"active").read_text(), "1")
            self.assertFalse((worker/"prefix").exists())
            self.assertEqual(chunk(0), b"Prefix")
            chunk(4, rotate)
            self.assertEqual((worker/"prefix").read_bytes(), b"abcd")
            self.assertFalse((worker/"visible").exists())
            self.assertEqual((owner/"active").read_text(), "2")
            self.assertEqual(activate("1", "2"), b"denied")
            self.assertEqual(activate("2", "1"), b"denied")
            chunk(4, "inactive")
            chunk(4, "inactive", "user")
            self.assertEqual(chunk(4, "tail", "replacement"), b"RemoteResultInvalid")
            self.assertFalse((worker/"visible").exists())
            self.assertEqual((worker/"prefix").read_bytes(), b"abcd")
            self.assertEqual(chunk(4, credential="replacement"), b"Visible")
            chunk(0, revoke, "replacement")
            chunk(0, "inactive", "replacement")
            self.assertEqual((owner/"active").read_text(), "revoked")
            self.assertEqual((worker/"visible").read_bytes(), b"abcdefgh")

    def test_competing_activation(self):
        from concurrent.futures import ThreadPoolExecutor
        from threading import Barrier

        with tempfile.TemporaryDirectory() as tmp, ThreadPoolExecutor(2) as pool:
            owner = Path(tmp)
            for name, reference in (("worker", "first.pub"), ("replacement", "next.pub")):
                (owner/reference).write_bytes(subprocess.check_output(
                    ["openssl", "x509", "-in", name+".pem", "-pubkey", "-noout"],
                    timeout=4))
            gate = Barrier(2)

            def compete(target):
                gate.wait(timeout=3)
                reply = subprocess.check_output(
                    [BINARY, "activate", "1", target, "none"], cwd=owner, timeout=4)
                return target, reply.strip()

            for _ in range(32):
                (owner/"active").write_text("1")
                outcomes = dict(pool.map(compete, ("2", "revoked")))
                self.assertCountEqual(outcomes.values(), [b"denied", b"activated"])
                winner = (owner/"active").read_text()
                self.assertEqual(outcomes[winner], b"activated")
                self.assertFalse((owner/"activation.tmp").exists())
                # Reconcile a service-wide revocation after either CAS winner.
                subprocess.run([BINARY, "revoke-service"], cwd=owner, timeout=4,
                               check=True, capture_output=True)
                self.assertEqual((owner/"active").read_text(), "revoked")

    def test_lost_provider_reply(self):
        for scenario in ("before", "after", "revoked"):
            with self.subTest(scenario=scenario), tempfile.TemporaryDirectory() as tmp:
                owner, provider = Path(tmp)/"owner", Path(tmp)/"provider"
                owner.mkdir()
                provider.mkdir()

                def invoke(*args, code=0, cwd=owner):
                    result = subprocess.run([BINARY, *args], cwd=cwd, timeout=4,
                                            capture_output=True)
                    self.assertEqual(result.returncode, code, result.stderr)
                    return result.stdout.strip()

                for name, ref in (("worker", "first.pub"), ("replacement", "next.pub")):
                    (owner/ref).write_bytes(subprocess.check_output(
                        ["openssl", "x509", "-in", name+".pem", "-pubkey", "-noout"],
                        timeout=4))
                active = owner/"active"
                peer = owner/"A.pub"
                active.write_text("1")
                peer.write_bytes((owner/"first.pub").read_bytes())
                self.assertEqual(invoke("permitted"), b"true")
                self.assertEqual(invoke("prepare"), b"prepared")
                intent = (owner/"intent").read_text()
                self.assertEqual(invoke("permitted"), b"false")
                self.assertEqual(invoke("activate", "1", "2", "none"), b"denied")
                self.assertEqual(invoke("reconcile", "none"), b"blocked")
                self.assertFalse((provider/"mutation").exists())
                invoke("provider", intent, code=45, cwd=provider)
                receipt = provider/"mutation"
                original = receipt.stat()
                self.assertEqual(invoke("prepare"), b"blocked")
                # A mismatched status response cannot authorize this intent.
                receipt.rename(provider/"saved")
                receipt.write_text("another-service")
                self.assertEqual(invoke("reconcile", "none"), b"blocked")
                receipt.unlink()
                (provider/"saved").rename(receipt)
                self.assertEqual(active.read_text(), "1")
                if scenario == "revoked":
                    self.assertEqual(invoke("revoke-service"), b"activated")
                    self.assertEqual(invoke("reconcile", "none"), b"revoked")
                    self.assertEqual(active.read_text(), "revoked")
                else:
                    invoke("reconcile", scenario, code=43 if scenario == "before" else 44)
                    self.assertEqual(active.read_text(), "1" if scenario == "before" else "2")
                    self.assertEqual(invoke("permitted"), b"false")
                    expected = b"activated" if scenario == "before" else b"confirmed"
                    self.assertEqual(invoke("reconcile", "none"), expected)
                    self.assertEqual(active.read_text(), "2")
                self.assertEqual(invoke("reconcile", "none"), b"blocked")
                self.assertEqual(invoke("permitted"), b"false")
                peer.write_bytes((owner/"next.pub").read_bytes())
                self.assertEqual(invoke("permitted"), b"false" if scenario == "revoked" else b"true")
                self.assertEqual(receipt.read_text(), intent)
                self.assertEqual(receipt.stat().st_ino, original.st_ino)
                self.assertEqual(receipt.stat().st_mtime_ns, original.st_mtime_ns)

    def test_valid(self):
        self.exchange()
        self.assertEqual(self.sent, 8)

    def test_wrong_name(self):
        with self.assertRaises(ssl.SSLCertVerificationError) as caught:
            self.exchange(hostname="elsewhere.test")
        self.assertIn("hostname mismatch", caught.exception.verify_message.lower())
        self.assertEqual(self.sent, 0)

    def test_untrusted_root(self):
        with self.assertRaises(ssl.SSLCertVerificationError):
            self.exchange(trust=False)
        self.assertEqual(self.sent, 0)

    def test_missing_certificate(self):
        with self.assertRaises(ssl.SSLError) as caught:
            self.exchange(worker=None)
        self.assertEqual(caught.exception.reason, "PEER_DID_NOT_RETURN_A_CERTIFICATE")
        self.assertEqual(self.sent, 0)

    def test_other_worker(self):
        with self.assertRaisesRegex(PermissionError, "worker"):
            self.exchange(worker="other")
        self.assertEqual(self.sent, 0)

    def test_protocol(self):
        with self.assertRaisesRegex(PermissionError, "protocol"):
            self.exchange(protocol="other")
        self.assertEqual(self.sent, 0)


if __name__ == "__main__":
    os.umask(0o077)
    source = Path(__file__).resolve().with_name("transfer.rs")
    with tempfile.TemporaryDirectory() as directory, contextlib.chdir(directory):
        BINARY = Path.cwd() / "bridge"
        subprocess.run(["rustc", "--edition=2021", "-Dwarnings", source, "-o", BINARY], check=True)
        provision()
        unittest.main(verbosity=2)
