import hashlib
from pathlib import Path
import tempfile
import unittest
from extraction import validate


class Extraction(unittest.TestCase):
    def test_exact_inventory(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            file = root / "proofs/lean/Funs.lean"
            file.parent.mkdir(parents=True)
            pins = {"proofs/lean/Funs.lean": hashlib.sha256(b"fixture").hexdigest()}
            with self.assertRaises(ValueError):
                validate(root, pins)
            file.write_bytes(b"fixture")
            self.assertEqual(validate(root, pins), "extracted-only")
            file.write_bytes(b"partial")
            with self.assertRaises(ValueError):
                validate(root, pins)
            file.unlink()
            file.symlink_to("other")
            with self.assertRaises(ValueError):
                validate(root, pins)
