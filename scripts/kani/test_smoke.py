import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

import smoke
from worker import FIXTURE


class SmokeTests(unittest.TestCase):
    def test_staging_only_changes_negative_harness(self):
        for case in smoke.CASES:
            with tempfile.TemporaryDirectory() as tmp:
                script = smoke.STAGE.replace('Path("/input")', f"Path({str(FIXTURE)!r})")
                subprocess.run([sys.executable, "-c", script, case], cwd=tmp, check=True)
                src = Path(tmp) / "src"
                self.assertEqual((src / "lib.rs").read_bytes(), (FIXTURE / "lib.rs").read_bytes())
                actual = (src / "verification.rs").read_bytes()
                expected = (FIXTURE / "verification.rs").read_bytes()
                self.assertTrue(actual.startswith(expected))
                self.assertEqual(actual != expected, case == "negative_control")
                self.assertEqual(smoke.MARKER.encode() in actual, case == "negative_control")
                compile(smoke.command(case)[2], "worker", "exec")

    def test_wrong_or_incomplete_positive_log_fails(self):
        ok = "Checking harness verification::exact_sum\nVERIFICATION:- SUCCESSFUL\n"
        smoke.validate("exact_sum", 0, ok)
        for status, log in [(1, ok), (0, ok * 2), (0, ok.replace("exact_sum", "other")),
                            (0, "verification::exact_sum"), (0, ok + "Status: FAILURE")]:
            with self.assertRaises(ValueError):
                smoke.validate("exact_sum", status, log)

    def test_negative_control_requires_specific_failure(self):
        log = ("Checking harness verification::negative_control\n"
               "- Status: FAILURE\n- Description: " + smoke.MARKER + "\nVERIFICATION:- FAILED")
        smoke.validate("negative_control", 1, log)
        for status, text in [(0, log), (137, log), (1, "compilation error"),
                             (1, log.replace(smoke.MARKER, "unrelated panic")), (1, log + "\n" + log)]:
            with self.assertRaises(ValueError):
                smoke.validate("negative_control", status, text)
