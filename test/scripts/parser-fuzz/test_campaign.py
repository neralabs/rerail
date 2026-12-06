"""Regression tests for campaign recovery. Run with python3 -m unittest parser_fuzz.test_campaign."""

import base64
import collections
import contextlib
import hashlib
from pathlib import Path
import sqlite3
import sys
import tempfile
import unittest
from types import SimpleNamespace
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[3] / "scripts/dev"))

from parser_fuzz import campaign


def options(out):
    return SimpleNamespace(
        out=out,
        dialect=["tree-json", "tape"],
        turn_seconds=31,
        seed=10,
        max_len=None,
        farm=False,
        farm_arch="arm64",
        turns=1,
        launchd=False,
        import_corpus=[],
        additional_seeds=None,
    )


def seeds(_):
    return collections.defaultdict(dict, tape={})


class CampaignTest(unittest.TestCase):
    def test_interrupted_turn_keeps_time_corpus_and_depth_tier(self):
        with tempfile.TemporaryDirectory() as tmp:
            out = Path(tmp)
            args = options(out)
            data = b"retained"
            name = hashlib.sha1(data).hexdigest()

            def interrupt(db, directory, cfg, spec, attempt, farm):
                self.assertEqual((spec["seconds"], spec["target"], spec["tier"]), (31, "tree-json", 0))
                campaign.store_file(
                    out / "tree-json",
                    attempt,
                    dict(directory="corpus", name=name, data=base64.b64encode(data)),
                )
                with db:
                    db.execute("UPDATE attempts SET seconds=13 WHERE id=?", (attempt,))
                raise KeyboardInterrupt

            with patch.object(campaign, "run_turn", interrupt), self.assertRaises(KeyboardInterrupt):
                campaign.run(args, seeds)
            with contextlib.closing(sqlite3.connect(out / campaign.DB)) as db, db:
                # SIGKILL leaves the row running. The new owner must recover it too.
                db.execute("UPDATE attempts SET state='running'")
            visits = []

            def finish(db, directory, cfg, spec, attempt, farm):
                visits.append((spec["target"], spec["tier"], spec["seconds"], spec["seed"]))
                return "done", None

            args.dialect = None
            args.turn_seconds = None
            args.turns = 3
            with patch.object(campaign, "run_turn", finish):
                self.assertEqual(campaign.run(args, seeds), 0)
            self.assertEqual(
                visits, [("tree-json", 0, 18, 11), ("tape", 0, 31, 12), ("tree-json", 1, 31, 13)]
            )
            self.assertEqual((out / "tree-json/corpus" / name).read_bytes(), data)
            with contextlib.closing(sqlite3.connect(out / campaign.DB)) as db:
                self.assertEqual(
                    db.execute("SELECT state FROM attempts WHERE id=1").fetchone()[0], "interrupted"
                )

    def test_partial_import_resumes_from_the_original_source(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            out = root / "state"
            out.mkdir()
            src = root / "old/tape/corpus"
            src.mkdir(parents=True)
            (src / "fixture").write_bytes(b"existing")
            args = options(out)
            args.import_corpus = [root / "old"]
            digest = hashlib.sha1(b"existing").hexdigest()
            original = campaign.atomic

            def fail(path, data):
                if path.name == digest:
                    raise OSError("simulated interruption")
                original(path, data)

            with contextlib.closing(sqlite3.connect(out / campaign.DB)) as db:
                with patch.object(campaign, "atomic", fail), self.assertRaises(OSError):
                    campaign.initialize(db, out, args, seeds)
                args.import_corpus = []
                args.dialect = None
                campaign.initialize(db, out, args, seeds)
            self.assertEqual((out / "tape/corpus" / digest).read_bytes(), b"existing")
            self.assertFalse((out / "initializing.json").exists())

    def test_repeated_checkpoint_preserves_content_and_rejects_wrong_digest(self):
        with tempfile.TemporaryDirectory() as tmp:
            out = Path(tmp)
            event = dict(
                directory="corpus", name=hashlib.sha1(b"seed").hexdigest(), data=base64.b64encode(b"seed")
            )
            campaign.store_file(out, 1, event)
            campaign.store_file(out, 2, event)
            with self.assertRaises(ValueError):
                campaign.store_file(out, 2, {**event, "data": base64.b64encode(b"different")})
            self.assertEqual((out / "corpus" / event["name"]).read_bytes(), b"seed")

    def test_store_file_accepts_libfuzzer_artifacts_and_checks_sha1(self):
        with tempfile.TemporaryDirectory() as tmp:
            out = Path(tmp)
            payload = b"[[[[[[[[[[[[[[[[[[[[[[[[[[[[[["
            sha1 = hashlib.sha1(payload).hexdigest()
            for kind in ("crash", "oom", "timeout", "slow-unit"):
                name = f"{kind}-{sha1}"
                event = dict(directory="findings", name=name, data=base64.b64encode(payload))
                campaign.store_file(out, 7, event)
                self.assertEqual((out / "findings/7" / name).read_bytes(), payload)
            with self.assertRaises(ValueError):
                campaign.store_file(
                    out, 7, dict(directory="findings", name=f"oom-{sha1}", data=base64.b64encode(b"wrong"))
                )

    def test_sync_seeds_appends_new_regression_seeds_on_resume(self):
        with tempfile.TemporaryDirectory() as tmp:
            out = Path(tmp)
            base = out / "java"
            (base / "seeds").mkdir(parents=True)
            old_data = b"class A {}"
            old_sha = hashlib.sha256(old_data).hexdigest()
            (base / "seeds" / old_sha).write_bytes(old_data)
            (base / "seeds.json").write_text(
                f'[{{"sha256":"{old_sha}","origin":"initial","bytes":{len(old_data)}}}]'
            )
            new_data = b"(0x"
            new_sha = hashlib.sha256(new_data).hexdigest()
            added = campaign.sync_seeds(
                out,
                ["java"],
                lambda _: {"java": {old_sha: ("initial", old_data), new_sha: ("regression/ne1", new_data)}},
            )
            self.assertEqual(added, 1)
            self.assertEqual((base / "seeds" / new_sha).read_bytes(), new_data)
            self.assertIn(new_sha, (base / "seeds.json").read_text())

    def test_choose_target_prioritizes_first_pass_then_coverage_velocity(self):
        with tempfile.TemporaryDirectory() as tmp:
            db_path = Path(tmp) / campaign.DB
            cfg = {"targets": ["java", "python", "rust"]}
            with contextlib.closing(sqlite3.connect(db_path)) as db:
                db.execute("""CREATE TABLE attempts
                    (id INTEGER PRIMARY KEY, turn INTEGER, target TEXT, tier INTEGER, state TEXT,
                     seconds INTEGER DEFAULT 0, stats TEXT DEFAULT '{}', updated INTEGER, revision TEXT, detail TEXT)""")
                # First pass visits in order.
                self.assertEqual(campaign.choose_target(db, cfg, set(), 0), "java")
                with db:
                    db.execute("INSERT INTO attempts VALUES (1,0,'java',0,'done',60,'{\"edges\":100}',1,'r1',NULL)")
                    db.execute("INSERT INTO attempts VALUES (2,1,'python',0,'done',60,'{\"edges\":500}',2,'r1',NULL)")
                    db.execute("INSERT INTO attempts VALUES (3,2,'rust',0,'done',60,'{\"edges\":120}',3,'r1',NULL)")
                # All visited once: python gained 500 edges vs java 100 / rust 120 -> python wins.
                self.assertEqual(campaign.choose_target(db, cfg, set(), 3), "python")
                # Respects held set.
                self.assertEqual(campaign.choose_target(db, cfg, {"python"}, 3), "rust")

    def test_sync_new_targets_adopts_aot_and_bootstraps_corpus(self):
        with tempfile.TemporaryDirectory() as tmp:
            out = Path(tmp)
            (out / "json/corpus").mkdir(parents=True)
            sample = b'{"x": [1, 2]}'
            sample_sha1 = hashlib.sha1(sample).hexdigest()
            (out / "json/corpus" / sample_sha1).write_bytes(sample)
            cfg = {"version": 1, "targets": ["json"], "all_targets": True}
            with contextlib.closing(sqlite3.connect(out / campaign.DB)) as db:
                db.execute("CREATE TABLE settings (id INTEGER PRIMARY KEY, config TEXT NOT NULL)")
                with db:
                    db.execute("INSERT INTO settings VALUES (1, ?)", ('{"version":1,"targets":["json"],"all_targets":true}',))
                seed_data = b'{"a":1}'
                seed_sha = hashlib.sha256(seed_data).hexdigest()
                added = campaign.sync_new_targets(
                    db,
                    out,
                    cfg,
                    lambda _: {
                        "json": {seed_sha: ("json", seed_data)},
                        "aot-json": {seed_sha: ("json/seed", seed_data)},
                    },
                )
            self.assertEqual(added, ["aot-json"])
            self.assertEqual(cfg["targets"], ["json", "aot-json"])
            self.assertEqual((out / "aot-json/seeds" / seed_sha).read_bytes(), seed_data)
            self.assertEqual((out / "aot-json/corpus" / sample_sha1).read_bytes(), sample)


if __name__ == "__main__":
    unittest.main()
