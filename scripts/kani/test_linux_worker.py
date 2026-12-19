import hashlib
from pathlib import Path
import tempfile
import unittest

import linux_worker

IMAGE = "sha256:" + "b" * 64


class LinuxWorkerTests(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name).resolve()
        self.source = self.root / "private"
        self.source.mkdir(mode=0o700)
        (self.source / "Cargo.lock").write_text("example")
        self.args = ["--image", IMAGE, "--workspace-v2", "proofs", str(self.source),
                     "demo-counter", "proofs::monotone", "1", linux_worker.TARGET]

    def test_pinned_image_and_private_read_only_mount(self):
        args = linux_worker.docker_args(self.args, self.root)
        self.assertEqual(args[:3], ["docker", "run", "--rm"])
        self.assertIn("--pull=never", args)
        self.assertIn(IMAGE, args)
        self.assertEqual(args[args.index("--network") + 1], "none")
        self.assertEqual(args[args.index("--mount") + 1],
                         f"type=bind,src={self.root}/input,dst=/input,readonly")
        self.assertEqual(args[args.index("--features") + 1], "proofs")
        self.assertEqual(self.source.stat().st_mode & 0o777, 0o700)
        self.assertEqual((self.root / "input").stat().st_mode & 0o777, 0o755)
        compile(linux_worker.RUN, "container", "exec")

    def test_rejects_unpinned_or_wrong_target(self):
        for args in [self.args[2:], [*self.args[:-1], "aarch64-apple-darwin"],
                     ["--image", "example:latest", *self.args[2:]]]:
            with self.assertRaises(ValueError):
                linux_worker.docker_args(args, self.root)

    def test_symlinks_fail_before_mount(self):
        (self.source / "link").symlink_to(self.root)
        with self.assertRaisesRegex(ValueError, "symlink"):
            linux_worker.docker_args(self.args, self.root)

    def test_live_test_pins_linux_launcher(self):
        worker = Path(linux_worker.__file__)
        pin = hashlib.sha256(worker.read_bytes()).hexdigest()
        self.assertIn(f"pin={pin}", worker.with_name("test-workspace.sh").read_text())

    def test_budget_applies_to_timeout_memory_swap_and_kernel_probe(self):
        args = linux_worker.docker_args(
            [*self.args[:2], "--limits", "90", "2048", *self.args[2:]], self.root)
        for key in ("--memory", "--memory-swap"):
            self.assertEqual(args[args.index(key) + 1], "2048m")
        self.assertEqual(args[args.index("timeout") + 3], "90s")
        self.assertEqual(args[args.index(linux_worker.RUN) + 1], "2048")

    def test_invalid_budgets_never_launch(self):
        for timeout, memory in [("0", "512"), ("-1", "128"), ("1", "0"),
                                ("1", "4097"), ("4294967296", "100"), ("1s", "256")]:
            with self.subTest(timeout=timeout, memory=memory), self.assertRaises(ValueError):
                linux_worker.docker_args(
                    [*self.args[:2], "--limits", timeout, memory, *self.args[2:]], self.root)
