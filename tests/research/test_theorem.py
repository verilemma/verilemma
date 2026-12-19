from pathlib import Path
import unittest
from theorem import EXPECTED, audit, reviewed


class Theorem(unittest.TestCase):
    def test_theorem_and_dependencies(self):
        audit(EXPECTED + "\n")
        for output in ["", EXPECTED * 2, EXPECTED.replace("exactSum", "other"),
                       EXPECTED.replace("propext", "sorryAx"), EXPECTED + "\nwarning",
                       EXPECTED.replace("Quot.sound", "untrusted")]:
            with self.assertRaises(ValueError):
                audit(output)

    def test_reviewed_bytes_only(self):
        source = reviewed(Path(__file__).with_name("ByteSum.lean").read_bytes())
        for change in [b"sorry", b"admit", b"exact unchecked x y"]:
            with self.assertRaises(ValueError):
                reviewed(source.replace(b"exact Nat.mod_eq_of_lt (by omega)", change))
