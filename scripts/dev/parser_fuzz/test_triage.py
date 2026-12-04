"""Unit tests for parser_fuzz.triage. Run with python3 -m unittest discover scripts/dev/parser_fuzz."""

import hashlib
import json
from pathlib import Path
import tempfile
import unittest

from . import triage


class TriageTest(unittest.TestCase):
    def test_collect_deduplicates_diagnostics_and_prioritizes_artifacts(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            out = root / "state"
            reg = root / "fuzz_regressions.jsonl"
            reg.write_text(
                json.dumps({"id": "existing", "dialect": "python", "issue": "covered", "text": "x = 1\n"})
                + "\n"
            )
            # Two duplicate CSS table-missing diagnostics -> 1 group, shortest selected.
            css_dir = out / "css/findings/12"
            css_dir.mkdir(parents=True)
            for data in (b":::ls:s\nlong input\n", b":::ls:s\n"):
                sha = hashlib.sha256(data).hexdigest()
                (css_dir / f"{sha}.input").write_bytes(data)
                (css_dir / f"{sha}.diagnostic").write_text(
                    "16: code Entry { kind: 126, field: 0, flags: 4, alias: None, classes: [] } is not in the language's table"
                )
            # One covered python finding -> hidden unless include_covered=True.
            py_dir = out / "python/findings/13"
            py_dir.mkdir(parents=True)
            py_data = b"x = 1\n"
            py_sha = hashlib.sha256(py_data).hexdigest()
            (py_dir / f"{py_sha}.input").write_bytes(py_data)
            (py_dir / f"{py_sha}.diagnostic").write_text("16: node record mismatch at 1: expected=kind: \"a\"")
            # One libFuzzer timeout artifact in javascript -> ranked before table-missing/mismatch.
            js_dir = out / "javascript/findings/14"
            js_dir.mkdir(parents=True)
            js_data = b"a[[[[[[[[["
            js_sha1 = hashlib.sha1(js_data).hexdigest()
            (js_dir / f"timeout-{js_sha1}").write_bytes(js_data)

            groups = triage.collect_findings(out, regressions_path=reg)
            self.assertEqual([(g["target"], g["category"], g["count"]) for g in groups], [
                ("javascript", "timeout", 1),
                ("css", "table-missing", 2),
            ])
            self.assertEqual(groups[1]["shortest_bytes"], len(b":::ls:s\n"))

            all_groups = triage.collect_findings(out, include_covered=True, regressions_path=reg)
            self.assertEqual(len(all_groups), 3)
            self.assertTrue(any(g["target"] == "python" and g["covered"] for g in all_groups))

    def test_promote_appends_and_rejects_duplicates(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            reg = root / "fuzz_regressions.jsonl"
            inp = root / "repro.java"
            inp.write_text("(0x", encoding="utf-8")

            entry = triage.promote_finding(
                inp, dialect="java", regression_id="java-oom-0x", issue="NE-1 zero-width hex", regressions_path=reg
            )
            self.assertEqual(entry["id"], "java-oom-0x")
            self.assertEqual(len(triage.load_regressions(reg)), 1)

            with self.assertRaises(ValueError):
                triage.promote_finding(
                    inp, dialect="java", regression_id="java-oom-0x", issue="dup id", regressions_path=reg
                )
            with self.assertRaises(ValueError):
                triage.promote_finding(
                    inp, dialect="java", regression_id="java-oom-0x-2", issue="dup text", regressions_path=reg
                )
