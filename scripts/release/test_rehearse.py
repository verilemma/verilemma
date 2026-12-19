import io
from pathlib import Path
import tarfile
import tempfile
import unittest
from rehearse import VERSION, check_packages, unpack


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

    def test_rejects_legacy_dependencies_extra_binaries_and_missing_execution(self):
        library = dict(name="verilemma", version=VERSION, dependencies=[],
                       targets=[dict(name="verilemma", kind=["lib"])])
        dep = dict(name="verilemma", req="=" + VERSION, features=["execution"])
        cli = dict(name="cargo-verilemma", version=VERSION, dependencies=[dep],
                   targets=[dict(name="cargo-verilemma", kind=["bin"])])
        check_packages([library, cli])
        for packages in [
            [dict(library, dependencies=[dict(dep, name="verilemma-core")]), cli],
            [dict(library, targets=library["targets"] + cli["targets"]), cli],
            [library, dict(cli, dependencies=[dict(dep, features=[])])],
            [library, dict(cli, dependencies=[dict(dep, req="*")])],
            [library, cli, dict(library, name="verilemma-core")],
        ]:
            with self.subTest(packages=packages), self.assertRaises(ValueError):
                check_packages(packages)
