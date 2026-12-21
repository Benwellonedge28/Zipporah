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
    def setUp(self):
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

    def exchange(self, hostname="owner.test", worker="worker", protocol="zip/1", trust=True):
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
        self.sent = s.write(b"abcdefgh")
        self.relay(so, ci, reverse=True)
        self.assertEqual(c.read(8), b"abcdefgh")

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
    with tempfile.TemporaryDirectory() as directory, contextlib.chdir(directory):
        provision()
        unittest.main(verbosity=2)
