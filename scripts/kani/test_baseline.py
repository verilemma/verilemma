import unittest
import baseline


class InventoryTests(unittest.TestCase):
    def test_incomplete_inventory_cannot_be_accepted(self):
        compile(baseline.INVENTORY, "inventory", "exec")
        tools = {name: {"sha256": digest}
                 for name, digest in baseline.LOCK[baseline.LINUX]["binaries"].items()}
        data = dict(kani=f"Kani Rust Verifier {baseline.VERSION} (cargo plugin)\nCBMC 6.11.0",
                    rustc=f"rustc 1.100.0-nightly (8925ea358 2026-08-20)\nhost: {baseline.LINUX}",
                    cbmc="6.11.0", tools=tools)
        baseline.validate_inventory(data)
        for key, value in [("kani", "0.68.0-rc1"), ("rustc", "rustc nightly"), ("cbmc", "6.10.0")]:
            with self.assertRaises(ValueError):
                baseline.validate_inventory({**data, key: value})
        tools["cbmc"]["sha256"] = "0" * 64
        with self.assertRaises(ValueError):
            baseline.validate_inventory(data)
