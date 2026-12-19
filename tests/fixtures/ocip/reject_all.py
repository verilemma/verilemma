"""Require a real assertion failure for a reducer that refuses valid input."""
from pathlib import Path
from tempfile import TemporaryDirectory
import json
import shutil

from verify import HERE, run, CLAIMS

with TemporaryDirectory() as tmp:
    source = Path(tmp)
    for file in [*HERE.glob("*.rs"), HERE / "Cargo.lock", HERE / "Cargo.toml"]:
        shutil.copy(file, source)
    session = source / "session.rs"
    original = session.read_text()
    if original.count("if self.phase !=") != 1:
        raise ValueError("mutation site changed")
    session.write_text(original.replace("if self.phase !=", "if true || self.phase !="))
    name = "session::transition"
    proc, _, result = run(name, source)
    if not proc.returncode or not any(
        c["function"] == name and c["category"] == "assertion"
        and c["description"] == json.dumps(CLAIMS[name][0])
        and c["status"] == "Failure" for c in result["checks"]
    ):
        raise ValueError((proc.returncode, result["status"]))
    print("Always-reject reducer failed the session assertion as expected.")
