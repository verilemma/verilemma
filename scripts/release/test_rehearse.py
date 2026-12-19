import io
from pathlib import Path
import tarfile
import tempfile
import unittest
from rehearse import VERSION, unpack


class Rehearsal(unittest.TestCase):
    def test_rejects_unexpected_and_incomplete_archives(self):
        for path in ("src/../../outside", "tests/test.rs", "LICENSE", "src/lib.rs"):
            with self.subTest(path=path), tempfile.TemporaryDirectory() as tmp:
                root = Path(tmp)
                archive = root / "sample.crate"
                with tarfile.open(archive, "w") as tar:
                    entry = tarfile.TarInfo(f"sample-{VERSION}/{path}")
                    entry.size = 1
                    tar.addfile(entry, io.BytesIO(b"x"))
                with self.assertRaises(ValueError):
                    unpack(archive, root / "dest", "sample")
                self.assertFalse((root / "dest/outside").exists())
