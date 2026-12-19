import socket
import subprocess
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

import worker

IMAGE = "sha256:" + "a" * 64


class WorkerTests(unittest.TestCase):
    def test_no_writable_host_mount_or_network(self):
        args = worker.create_args(IMAGE, "test", ["true"])
        for key, value in [("--network", "none"), ("--cap-drop", "ALL"),
                           ("--user", "10001:10001"), ("--pull=never", None),
                           ("--security-opt", "no-new-privileges=true")]:
            self.assertIn(key, args)
            if value is not None:
                self.assertEqual(args[args.index(key) + 1], value)
        self.assertIn("--read-only", args)
        self.assertEqual(args.count("--mount"), 1)
        self.assertEqual(args[args.index("--mount") + 1],
                         f"type=bind,src={worker.FIXTURE},dst=/input,readonly")
        self.assertEqual(args[-2:], [IMAGE, "true"])
        compile(worker.ISOLATION_PROBE, "isolation", "exec")

    @patch("socket.if_nameindex", return_value=[(1, "lo"), (2, "tun0")])
    def test_only_dormant_extra_interfaces_are_allowed(self, interfaces):
        for flags, state, allowed in [("0x0", "down", True), ("0x1", "down", False),
                                      ("0x0", "unknown", False)]:
            with self.subTest(flags=flags, state=state), patch.object(
                    Path, "read_text", side_effect=["0x9", flags, state]):
                scope = {"Path": Path, "socket": socket}
                if allowed:
                    exec(worker.INTERFACE_CHECK, scope)
                else:
                    with self.assertRaises(SystemExit):
                        exec(worker.INTERFACE_CHECK, scope)

    def test_no_mutable_tag(self):
        with self.assertRaises(ValueError):
            worker.create_args("example:latest", "test", ["true"])

    @patch("worker.subprocess.run")
    def test_cleanup_after_timeout(self, run):
        run.side_effect = [None, subprocess.TimeoutExpired("start", 1), None]
        with tempfile.TemporaryDirectory() as tmp, self.assertRaises(subprocess.TimeoutExpired):
            worker.isolation_check(IMAGE, Path(tmp))
        cleanup = run.call_args.args[0]
        self.assertEqual(cleanup[:3], ["docker", "rm", "-f"])
        self.assertEqual(cleanup[-1], run.call_args_list[0].args[0][3])

    def test_resource_options_and_probe(self):
        args = worker.create_args(IMAGE, "test", ["true"])
        for key, expected in [("--memory", "4096m"), ("--memory-swap", "4096m"),
                              ("--cpus", "2"), ("--pids-limit", "256")]:
            self.assertEqual(args[args.index(key) + 1], expected)
        compile(worker.RESOURCE_PROBE, "resources", "exec")

    def test_oom_is_distinct_from_timeout_and_normal_exit(self):
        state = dict(Status="exited", Error="", OOMKilled=True, ExitCode=137)
        with self.assertRaises(worker.ResourceFailure):
            worker.exit_code("test", state)
        state["OOMKilled"] = False
        self.assertEqual(worker.exit_code("test", state), 137)
        state["Status"] = "running"
        with self.assertRaises(RuntimeError):
            worker.exit_code("test", state)
