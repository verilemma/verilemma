import unittest
from inventory import inventory


class Inventory(unittest.TestCase):
    def setUp(self):
        self.package = dict(id="private-path", name="example", version="1.0.0",
                            source="registry+https://github.com/rust-lang/crates.io-index",
                            license="MIT")
        self.lock = {"package": [dict(self.package, checksum="a" * 64)]}
        self.metadata = {"packages": [self.package],
                         "resolve": {"nodes": [dict(id="private-path", dependencies=[])]}}

    def test_checksum_without_local_identity(self):
        result = inventory(self.metadata, self.lock)
        self.assertNotIn("private-path", str(result))
        self.assertEqual(result["components"][0]["hashes"][0]["content"], "a" * 64)

    def test_incomplete_graph(self):
        self.metadata["resolve"]["nodes"].clear()
        with self.assertRaises(ValueError):
            inventory(self.metadata, self.lock)

    def test_unreviewed_source(self):
        self.package["source"] = "git+unknown"
        with self.assertRaises(ValueError):
            inventory(self.metadata, self.lock)
