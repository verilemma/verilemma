import unittest
from collect import receipt

REPO = "verilemma/verilemma"
SHA = "a" * 64


class Collection(unittest.TestCase):
    def setUp(self):
        self.run = dict(id=42, head_sha=SHA, event="pull_request", status="completed",
                        conclusion="success", path=".github/workflows/check.yml",
                        repository=dict(full_name=REPO, id=7), run_attempt=1)
        self.event = dict(action="completed", workflow_run=self.run)
        self.artifact = dict(id=8, name="workspace-checks-" + SHA, expired=False,
                             size_in_bytes=128, digest="sha256:" + "b" * 64,
                             workflow_run=dict(id=42, head_sha=SHA, repository_id=7))
        self.listing = dict(total_count=1, artifacts=[self.artifact])

    def test_diagnostic_only(self):
        result = receipt(self.event, self.listing, REPO)
        self.assertEqual(result["classification"], "untrusted-diagnostic")
        self.assertEqual(result["artifact"], 8)

    def test_tampering(self):
        for record, changes in [
            (self.run, dict(path="spoof.yml", conclusion="failure", run_attempt=2,
                            head_sha="b" * 64, event="push")),
            (self.artifact, dict(expired=True, size_in_bytes=10**9,
                                 digest="missing", name="../other")),
            (self.artifact["workflow_run"], dict(id=99, repository_id=0, head_sha="b" * 64)),
            (self.listing, dict(total_count=2, artifacts=[self.artifact] * 2)),
        ]:
            for key, value in changes.items():
                with self.subTest(key=key):
                    old = record[key]
                    record[key] = value
                    with self.assertRaises(ValueError):
                        receipt(self.event, self.listing, REPO)
                    record[key] = old
