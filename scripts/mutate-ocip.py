"""Check seeded fixture defects against specific native test obligations."""
from pathlib import Path
import shutil
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1] / "tests/fixtures/ocip"
BOUNDARY = "envelope::all_flags_and_length_boundaries_match_independent_decoder"
SHORT = "envelope::short_headers_and_payloads_never_complete"
BODY = "envelope::returns_original_payload_and_suffix_including_zero_length"
ORDER = "session::rejects_terminal_states_and_misordered_chunks_without_mutation"
CHAIN = "session::valid_chain_including_empty_chunk_reaches_exact_capacity"
OVERFLOW = "session::independently_checks_every_counter_at_overflow_boundaries"
CASES = [
    ("P04", BOUNDARY, "u32::from_be_bytes", "u32::from_le_bytes"),
    ("P03", BOUNDARY, "*flag != 0", "*flag == 1"),
    ("P01", BODY, "length > cap", "length >= cap"),
    ("P02", SHORT, "None => Frame::NeedMore", "None => Frame::Rejected"),
    ("P03", BODY, "Frame::Complete { payload, rest },", "Frame::Complete { payload: rest, rest: payload },"),
    ("P05", ORDER, "seq != self.next_seq", "false"),
    ("P05", ORDER, "offset != self.next_offset", "false"),
    ("P06", ORDER, "self.phase != Phase::Active", "false"),
    ("P08", ORDER, "len > chunk_cap", "false"),
    ("P08", CHAIN, "pending > pending_cap", "false"),
    ("P05", OVERFLOW, "self.next_seq.checked_add(1)", "Some(self.next_seq.wrapping_add(1))"),
    ("P06", CHAIN, "if pending > pending_cap {", "if pending > pending_cap { self.pending = 0;"),
    ("positive", CHAIN, "if self.phase !=", "if true || self.phase !="),
]


def compile_suite(work):
    subprocess.run(["rustc", "--edition", "2024", "--test", "-A", "warnings",
                    "suite.rs", "-o", "suite"], cwd=work, check=True)


with tempfile.TemporaryDirectory() as tmp:
    work = Path(tmp)
    for file in ROOT.glob("*.rs"):
        shutil.copy(file, work)
    compile_suite(work)
    subprocess.run([work / "suite"], check=True)
    for obligation, test, old, new in CASES:
        path = work / (test.split("::")[0] + ".rs")
        original = path.read_text()
        if original.count(old) != 1:
            raise ValueError(f"ambiguous mutation site: {old}")
        path.write_text(original.replace(old, new))
        compile_suite(work)
        path.write_text(original)
        run = subprocess.run([work / "suite", "--exact", test], capture_output=True, text=True)
        if run.returncode != 101 or f"test {test} ... FAILED" not in run.stdout:
            raise ValueError(f"expected named test failure for {old}: {run.stdout}")
        print(f"{obligation} {old} -> {new} rejected by {test}")
