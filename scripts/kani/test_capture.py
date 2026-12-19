import json
import unittest

import capture
from provision import MAC, VERSION, digest
from smoke import CASES
from worker import ROOT, FIXTURE


class CaptureTests(unittest.TestCase):
    def test_raw_exports_match_run_index_and_source(self):
        folder = ROOT / "tests/fixtures/kani" / VERSION
        index = json.loads((folder / "index.json").read_bytes())
        self.assertEqual(index["target"], MAC)
        self.assertEqual(set(index["runs"]), set(CASES) | set(capture.CONTROLS))
        for name, expected in index["inputs"].items():
            self.assertEqual(digest(FIXTURE / name), expected)
        for case, run in index["runs"].items():
            raw = folder / f"{case}.stdout"
            self.assertEqual(digest(raw), run["sha256"])
            doc = json.loads(raw.read_bytes())
            self.assertEqual(doc["metadata"]["target"], MAC)
            self.assertEqual(doc["metadata"]["kani_version"], VERSION)
            self.assertEqual(doc["harness_metadata"][0]["pretty_name"], run["harness"])
