import unittest
from charon import inventory, NAME


class Charon(unittest.TestCase):
    def test_partial_exports(self):
        meta = dict(name=NAME, is_local=True, has_errors=False)
        function = dict(def_id=20, item_meta=meta, body={"Structured": {"span": 1}})
        slots = [None] * 20 + [function]
        crate = dict(preset="Aeneas", crate_name="byte_claim", fun_decls=slots)
        export = dict(charon_version="0.1.333", has_errors=False, translated=crate)
        self.assertEqual(inventory(export), "byte_claim::sum")
        for record, changes in [
            (export, dict(charon_version="new", has_errors=True)),
            (crate, dict(fun_decls=slots[:-1])),
            (function, dict(body=None, def_id=19)),
            (meta, dict(name=[], is_local=False, has_errors=True)),
        ]:
            for key, value in changes.items():
                with self.subTest(key=key):
                    old = record[key]
                    record[key] = value
                    with self.assertRaises(ValueError):
                        inventory(export)
                    record[key] = old
