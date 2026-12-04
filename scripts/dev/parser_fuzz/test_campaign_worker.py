"""Run from this directory with python3 -m unittest test_campaign_worker."""

import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch
import zipfile

import campaign_worker as worker


class CampaignWorkerTest(unittest.TestCase):
    def test_stalled_worker_has_an_idle_timeout(self):
        with tempfile.TemporaryDirectory() as tmp:
            base = Path(tmp)
            work = base / "work"
            work.mkdir()
            driver = base / "driver"
            driver.write_text(
                "#!/usr/bin/env python3\n"
                "import os, time\n"
                "assert os.environ['RERAIL_TEST_TIMEOUT'] == '0'\n"
                "time.sleep(60)\n"
            )
            driver.chmod(0o700)
            packet = base / "turn.zip"
            with zipfile.ZipFile(packet, "w") as z:
                z.writestr(
                    "turn.json",
                    json.dumps(
                        dict(target="tree-json", tier=0, seed=1, max_len=5, literals=False, seconds=1)
                    ),
                )
            meta = {"rustc": "test", "runtime_sha256": "test"}
            with (
                patch.object(worker, "build", return_value=(driver, meta)),
                patch.object(worker, "IDLE_SECONDS", 1),
                patch.object(worker, "emit") as emit,
            ):
                worker.run(packet, work)
            kind, details = emit.call_args
            self.assertEqual(kind, ("finished",))
            self.assertFalse(details["ok"])
            self.assertIn("The fuzz callback count did not advance for 1 seconds.", details["detail"])

    def test_snapshot_streams_valid_libfuzzer_artifacts_only(self):
        import hashlib

        with tempfile.TemporaryDirectory() as tmp:
            work = Path(tmp)
            (work / "corpus").mkdir()
            (work / "findings").mkdir()
            payload = b"(0x"
            good_sha1 = hashlib.sha1(payload).hexdigest()
            (work / "findings" / f"oom-{good_sha1}").write_bytes(payload)
            # Partial/corrupt artifact whose sha1 does not match filename must not be streamed yet.
            (work / "findings" / f"crash-{'0' * 40}").write_bytes(b"partial")
            known = set()
            with patch.object(worker, "emit") as emit:
                worker.snapshot(work, known, 1.0, {})
            file_events = [c.kwargs for c in emit.call_args_list if c.args == ("file",)]
            self.assertEqual([e["name"] for e in file_events], [f"oom-{good_sha1}"])
            self.assertIn(("findings", f"oom-{good_sha1}"), known)
