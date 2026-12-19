import unittest
import baseline


class InventoryTests(unittest.TestCase):
    def test_incomplete_inventory_cannot_be_accepted(self):
        compile(baseline.INVENTORY, "inventory", "exec")
        tools = {name: {"sha256": "1" * 64}
                 for name in ("cargo-kani", "kani-compiler", "rustc", "cbmc")}
        data = dict(kani="kani " + baseline.KANI_VERSION, rustc="rustc nightly",
                    cbmc="test", tools=tools)
        baseline.validate_inventory(data)
        for suffix in ["0", "-rc.1", ".0"]:
            with self.assertRaises(ValueError):
                baseline.validate_inventory(dict(data, kani=data["kani"] + suffix))
        tools["cbmc"]["sha256"] = "unknown"
        with self.assertRaises(ValueError):
            baseline.validate_inventory(data)
