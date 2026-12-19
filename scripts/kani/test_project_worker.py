import hashlib
from pathlib import Path
import tempfile
import unittest

import project_worker


class ProjectWorkerTests(unittest.TestCase):
    def test_live_script_pins_worker_and_inventory(self):
        worker = Path(project_worker.__file__)
        pin = hashlib.sha256(worker.read_bytes()).hexdigest()
        script = worker.with_name("test-project.sh").read_text()
        self.assertIn(f"pin={pin}", script.splitlines())
        lock = worker.with_name("toolchains.json").read_bytes()
        self.assertEqual(hashlib.sha256(lock).hexdigest(), project_worker.LOCK_SHA256)

    def test_bad_tool_fails_before_execution(self):
        with tempfile.TemporaryDirectory() as tmp:
            home = Path(tmp)
            tools = home / "kani-0.68.0" / "bin"
            tools.mkdir(parents=True)
            (tools / "cbmc").write_bytes(b"replacement")
            with self.assertRaisesRegex(ValueError, "unexpected tool digest"):
                project_worker.inventory(home)
