import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

from prepare import VERSION, check_inventory, prepare


class Preparation(unittest.TestCase):
    def test_wrong_revision_or_dirty_source_produces_nothing(self):
        with tempfile.TemporaryDirectory() as tmp:
            out = Path(tmp) / "assets"
            for responses in [["other"], ["expected", " M Cargo.toml"]]:
                with patch("prepare.git", side_effect=responses), self.assertRaises(ValueError):
                    prepare("expected", out)
                self.assertFalse(out.exists())

    def test_rejects_stale_versions_and_missing_cli(self):
        names = ["verilemma", "cargo-verilemma"] + ["minimal-arithmetic", "verilemma-assist"]
        rows = [{"name": name, "bom-ref": f"workspace:{name}", "version": VERSION}
                for name in names]
        check_inventory({"components": rows}, VERSION)
        for change in [{"version": "0.1.0-dev"}, {"name": "other"}]:
            with self.assertRaises(ValueError):
                check_inventory({"components": [rows[0], dict(rows[1], **change), *rows[2:]]}, VERSION)
