from pathlib import Path
import subprocess
import tempfile
import unittest

from verify import manifest, verify, NAMESPACE


class SignedFixture(unittest.TestCase):
    def test_ephemeral_signature_and_tampering(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            key, trust = root / "test", root / "allowed"
            subprocess.run(["ssh-keygen", "-q", "-t", "ed25519", "-N", "", "-f", key],
                           check=True)
            trust.write_text("fixture " + (root / "test.pub").read_text())
            artifact = root / "sample"
            artifact.write_bytes(b"fixture")
            sums = root / "SHA256SUMS"
            sums.write_bytes(manifest(root, ["sample"]))
            subprocess.run(["ssh-keygen", "-q", "-Y", "sign", "-f", key, "-n", NAMESPACE,
                            sums], check=True)
            verify(root, ["sample"], trust, "fixture")
            with self.assertRaises(subprocess.CalledProcessError):
                verify(root, ["sample"], trust, "other")
            with self.assertRaises(ValueError):
                verify(root, ["../sample"], trust, "fixture")
            artifact.write_bytes(b"changed")
            with self.assertRaises(ValueError):
                verify(root, ["sample"], trust, "fixture")
            sums.write_bytes(manifest(root, ["sample"]))
            with self.assertRaises(subprocess.CalledProcessError):
                verify(root, ["sample"], trust, "fixture")
