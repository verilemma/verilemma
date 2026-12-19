"""Read the pinned LLBC inventory for the single byte fixture."""
import json
from pathlib import Path
import sys
from extraction import validate

NAME = [{"Ident": ["byte_claim", 0]}, {"Ident": ["sum", 0]}]


def inventory(export):
    if (set(export) != {"charon_version", "translated", "has_errors"}
            or export["charon_version"] != "0.1.333" or export["has_errors"] is not False):
        raise ValueError("unknown or failed LLBC export")
    crate = export["translated"]
    if crate["crate_name"] != "byte_claim" or crate["preset"] != "Aeneas":
        raise ValueError("unexpected crate or preset")
    functions = crate["fun_decls"]
    # Charon uses sparse indices. Empty slots for removed declarations are normal.
    local = [f for f in functions if f is not None and f["item_meta"]["is_local"] is True]
    if len(local) != 1:
        raise ValueError("unexpected local function inventory")
    function, = local
    meta = function["item_meta"]
    if (meta["name"] != NAME or meta["has_errors"] is not False
            or function["def_id"] != 20 or functions[20] is not function
            or not isinstance(function["body"], dict) or not function["body"].get("Structured")):
        raise ValueError("partial or unexpected local function")
    return "byte_claim::sum"


if __name__ == "__main__":
    root = Path(sys.argv[1])
    pins = json.loads(Path(__file__).with_name("extraction.json").read_text())
    validate(root, pins)
    print(inventory(json.loads((root / "proofs/lean/llbc/byte_claim.llbc").read_bytes())))
