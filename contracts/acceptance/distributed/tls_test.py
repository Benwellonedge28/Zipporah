"""Mutual TLS adapter checks using ephemeral credentials and in-memory records."""
import contextlib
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
                          ("other", "clientAuth")]:
        openssl("req", "-new", "-newkey", "ed25519", "-nodes", "-subj",
                f"/CN={name}.test", "-keyout", name+".key", "-out", "request")
        Path("extensions").write_text(
            f"subjectAltName=DNS:{name}.test\nextendedKeyUsage={purpose}\n"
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


    def test_signed_resume(self):
        with tempfile.TemporaryDirectory() as tmp:
            owner, worker = Path(tmp)/"owner", Path(tmp)/"worker"
            owner.mkdir()
            worker.mkdir()
            (worker/"A.key").write_bytes(Path("worker.key").read_bytes())
            def run(where, action, nonce, offset):
                return subprocess.check_output(
                    [BINARY, action, str(nonce), str(offset)], cwd=where, timeout=4)

            def chunk(offset, fault=None):
                c, ci, co, s, si, so = self.exchange(connect_only=True)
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
                payload = run(owner, "authorize", issued, frame[0])
                if fault == "signature":
                    self.assertEqual(payload, b"")
                    return
                self.assertEqual(len(payload), 4)
                self.assertEqual(run(owner, "authorize", issued, frame[0]), b"")
                if fault == "tail":
                    payload = payload[:-1] + b"x"
                s.write(payload)
                self.relay(so, ci, reverse=True)
                (worker/"chunk").write_bytes(c.read(4))
                return run(worker, "receive", nonce, offset).strip()

            chunk(0, "signature")
            self.assertFalse((worker/"prefix").exists())
            self.assertEqual(chunk(0), b"Prefix")
            self.assertEqual(chunk(4, "tail"), b"RemoteResultInvalid")
            self.assertFalse((worker/"visible").exists())
            self.assertEqual((worker/"prefix").read_bytes(), b"abcd")
            self.assertEqual(chunk(4), b"Visible")
            self.assertEqual((worker/"visible").read_bytes(), b"abcdefgh")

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
