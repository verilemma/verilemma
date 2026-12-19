"""Check the resolved license of every first-party package."""
import json
from pathlib import Path
import subprocess
import unittest

ROOT = Path(__file__).resolve().parents[2]


class License(unittest.TestCase):
    def test_project_packages_declare_mit(self):
        self.assertEqual((ROOT / "LICENSE").read_text().splitlines()[0], "MIT License")
        for project in (".", "examples/bounded-counter", "examples/feature-workspace",
                        "tests/fixtures/ocip", "tests/research/byte"):
            with self.subTest(project=project):
                metadata = subprocess.check_output(
                    ["cargo", "metadata", "--locked", "--offline", "--no-deps",
                     "--format-version", "1"], cwd=ROOT / project)
                packages = json.loads(metadata)["packages"]
                self.assertTrue(packages)
                for package in packages:
                    self.assertEqual(package["license"], "MIT", package["name"])
