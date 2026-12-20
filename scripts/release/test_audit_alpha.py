import unittest
from audit_alpha import check_lock


class RegistryReview(unittest.TestCase):
    def test_only_reviewed_registry_coordinates_and_digests_pass(self):
        expected = {("sample", "1"): "abc"}
        item = dict(name="sample", version="1", checksum="abc",
                    source="registry+https://github.com/rust-lang/crates.io-index")
        check_lock({"package": [item]}, expected)
        for field in item:
            with self.subTest(field=field), self.assertRaises(ValueError):
                check_lock({"package": [dict(item, **{field: "changed"})]}, expected)
