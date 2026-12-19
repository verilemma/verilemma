import unittest
from verus_probe import HERE, classify


class Verus(unittest.TestCase):
    def test_bypass(self):
        trusted = (HERE / "verus/trusted.rs").read_bytes()
        for summary in ["", "verification results:: 0 verified, 0 errors",
                        "verification results:: 1 verified, 0 errors"]:
            self.assertEqual(classify(trusted, 0, summary, ""), "rejected")
