"""Unit tests for parser_fuzz.triage. Run with python3 -m unittest discover scripts/dev/parser_fuzz."""

import hashlib
import json
from pathlib import Path
import sys
import tempfile
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[3] / "scripts/dev"))

from parser_fuzz import asan_replay, campaign, dictionaries, triage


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

    def test_minimize_bytes_shrinks_localized_failure(self):
        big = b"line1 foo bar\n" * 20 + b"prefix (0x suffix\n" + b"line2 baz qux\n" * 20
        minimized = triage.minimize_bytes(big, lambda d: b"(0x" in d)
        self.assertEqual(minimized, b"(0x")

    def test_build_dictionary_extracts_lexer_and_adversarial_tokens(self):
        java_dict = dictionaries.build_dictionary("java")
        self.assertIsNotNone(java_dict)
        self.assertIn('"0x"\n', java_dict)
        self.assertIn('"\\x00"\n', java_dict)
        self.assertIn('"sealed"\n', java_dict)
        self.assertIsNone(dictionaries.build_dictionary("tape"))
        self.assertIsNone(dictionaries.build_dictionary("tree-java"))

    def test_fallback_report_and_asan_input_collection(self):
        import contextlib
        import sqlite3

        with tempfile.TemporaryDirectory() as tmp:
            out = Path(tmp)
            (out / "java/corpus").mkdir(parents=True)
            (out / "java/corpus/a").write_bytes(b"class A {}")
            (out / "reader-metal/corpus").mkdir(parents=True)
            (out / "reader-metal/corpus/b").write_bytes(b"ignored")
            collected = asan_replay.collect_target_inputs(out)
            self.assertEqual(list(collected.keys()), ["java"])
            self.assertEqual(len(collected["java"]), 1)

            with contextlib.closing(sqlite3.connect(out / campaign.DB)) as db, db:
                db.execute("""CREATE TABLE attempts
                    (id INTEGER PRIMARY KEY, turn INTEGER, target TEXT, tier INTEGER, state TEXT,
                     seconds INTEGER DEFAULT 0, stats TEXT DEFAULT '{}', updated INTEGER, revision TEXT, detail TEXT)""")
                db.execute(
                    "INSERT INTO attempts VALUES (1,0,'java',0,'done',60,'{\"texts_checked\":100,\"valid_texts\":40,\"tree_sitter_fallbacks\":25,\"valid_fallbacks\":4,\"edges\":400,\"differences\":0}',1,'r1',NULL)"
                )
            self.assertEqual(triage.fallback_report(out, as_json=True), 0)


if __name__ == "__main__":
    unittest.main()
