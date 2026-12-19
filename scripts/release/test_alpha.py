"""Check the candidate package graph without enabling publication."""
import json
from pathlib import Path
import subprocess
import unittest

ROOT = Path(__file__).resolve().parents[2]
VERSION = "0.1.0-alpha.1"


class Alpha(unittest.TestCase):
    def test_candidate_graph(self):
        metadata = subprocess.check_output(
            ["cargo", "metadata", "--locked", "--offline", "--no-deps",
             "--format-version", "1"], cwd=ROOT)
        packages = {p["name"]: p for p in json.loads(metadata)["packages"]}
        todo = ["cargo-verilemma", "verilemma"]
        visited = set()
        while todo:
            name = todo.pop()
            if name in visited:
                continue
            visited.add(name)
            package = packages[name]
            self.assertEqual(package["version"], VERSION)
            self.assertTrue(package["description"])
            self.assertEqual(package["repository"], "https://github.com/verilemma/verilemma")
            self.assertEqual(package["publish"], [])
            for dep in package["dependencies"]:
                if dep.get("path"):
                    self.assertEqual(dep["req"], "=" + VERSION)
                    todo.append(dep["name"])
        self.assertEqual(visited, {"verilemma", "cargo-verilemma"})
        self.assertEqual([dep["name"] for dep in packages["cargo-verilemma"]["dependencies"]
                          if dep.get("path")], ["verilemma"])
        self.assertEqual(set(packages) - visited, {"minimal-arithmetic", "verilemma-assist"})
