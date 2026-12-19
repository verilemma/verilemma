import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

import fixture
from worker import FIXTURE, ROOT


class FixtureTests(unittest.TestCase):
    def test_configuration_changes_block_staging(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp).resolve()
            for name in fixture.MANIFESTS:
                (root / name).parent.mkdir(parents=True, exist_ok=True)
                shutil.copyfile(ROOT / name, root / name)
            fixture.check_configuration(root)
            for name in [*fixture.MANIFESTS, "examples/minimal-arithmetic/build.rs",
                         ".cargo/config.toml"]:
                path = root / name
                path.parent.mkdir(parents=True, exist_ok=True)
                with self.subTest(name=name), self.assertRaises(ValueError):
                    path.write_text('[features]\ndefault = ["stub"]')
                    fixture.check_configuration(root)
                path.unlink()
                if name in fixture.MANIFESTS:
                    shutil.copyfile(ROOT / name, path)

    def test_conditional_substitution_is_rejected_inside_worker(self):
        for name in fixture.SOURCES:
            with self.subTest(name=name), tempfile.TemporaryDirectory() as tmp:
                root = Path(tmp).resolve()
                src = shutil.copytree(FIXTURE, root / "input")
                with (src / name).open("a") as stream:
                    stream.write("\n#[cfg(kani)] fn substitute() {}\n")
                script = fixture.STAGING.replace('Path("/input")', f"Path({str(src)!r})")
                result = subprocess.run([sys.executable, "-c", script], cwd=root,
                                        capture_output=True, text=True)
                self.assertNotEqual(result.returncode, 0)
                self.assertIn(f"unreviewed fixture: {name}", result.stderr)
                self.assertFalse((root / "Cargo.toml").exists())
