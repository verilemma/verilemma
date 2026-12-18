"""Check the task ledger and its append-only development journal."""
import re
from datetime import date
from pathlib import Path

TASKS = Path(__file__).resolve().parents[1] / "docs" / "tasks"


def validate(ledger, journal):
    states = {}
    for row in ledger.splitlines():
        if not row.startswith("|") or row.startswith(("| ID ", "| ---")):
            continue
        parts = [cell.strip() for cell in row.strip("|").split("|")]
        if len(parts) != 3 or not parts[2]:
            raise ValueError(f"Invalid task row {row}")
        key, state, _ = parts
        if not re.fullmatch(r"VL-\d{3}[a-z]", key) or key in states:
            raise ValueError(f"Invalid or duplicate ID {key}")
        if state not in {"Done", "Open", "Active", "Blocked"}:
            raise ValueError(f"Invalid state for {key}")
        states[key] = state
    if not states:
        raise ValueError("Empty ledger")
    recorded = set()
    for entry in journal.split("\n## ")[1:]:
        heading, _, body = entry.partition("\n")
        key, _, day = heading.partition(" · ")
        date.fromisoformat(day)
        if key not in states:
            raise ValueError(f"Unknown journal task {key}")
        for label in ("Change", "Test", "Result", "Limits"):
            if not re.search(rf"^- {label} — \S", body, re.MULTILINE):
                raise ValueError(f"Missing {label} for {key}")
        recorded.add(key)
    for key, state in states.items():
        if state in {"Done", "Blocked"} and key not in recorded:
            raise ValueError(f"Missing journal entry for {key}")
    return states


if __name__ == "__main__":
    states = validate(*( (TASKS / name).read_text(encoding="utf-8")
                         for name in ("README.md", "journal.md") ))
    print(f"Validated {len(states)} tasks, {list(states.values()).count('Done')} done")
