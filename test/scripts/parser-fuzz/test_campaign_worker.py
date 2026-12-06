"""Run from this directory with python3 -m unittest test_campaign_worker."""

import json
from pathlib import Path
import sys
import tempfile
import unittest
from unittest.mock import patch
import zipfile

sys.path.insert(0, str(Path(__file__).resolve().parents[3] / "scripts/dev/parser_fuzz"))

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

    def test_preempted_worker_flushes_final_snapshot_and_marks_preempted(self):
        import hashlib
        import threading
        import time

        with tempfile.TemporaryDirectory() as tmp:
            base = Path(tmp)
            work = base / "work"
            work.mkdir()
            driver = base / "driver"
            sample = b"new-corpus-entry"
            sample_sha1 = hashlib.sha1(sample).hexdigest()
            driver.write_text(
                "#!/usr/bin/env python3\n"
                "import hashlib, json, os, signal, time\n"
                "from pathlib import Path\n"
                "stop = False\n"
                "def on_sig(s, f):\n"
                "    global stop; stop = True\n"
                "signal.signal(signal.SIGUSR1, on_sig)\n"
                "signal.signal(signal.SIGTERM, on_sig)\n"
                "print('#1 INITED cov: 5 ft: 9', flush=True)\n"
                f"(Path.cwd() / 'corpus' / {sample_sha1!r}).write_bytes({sample!r})\n"
                "out = Path(os.environ['RERAIL_FUZZ_FINDINGS'])\n"
                "while not stop:\n"
                "    (out / 'summary.json').write_text(json.dumps({'callbacks': 7, 'differences': 0}))\n"
                "    time.sleep(0.02)\n"
                "(out / 'summary.json').write_text(json.dumps({'callbacks': 9, 'differences': 0}))\n"
            )
            driver.chmod(0o700)
            packet = base / "turn.zip"
            with zipfile.ZipFile(packet, "w") as z:
                z.writestr(
                    "turn.json",
                    json.dumps(
                        dict(
                            target="json",
                            tier=0,
                            seed=1,
                            max_len=64,
                            literals=False,
                            seconds=60,
                            binary=str(driver),
                        )
                    ),
                )
            stop_event = threading.Event()
            threading.Timer(0.25, stop_event.set).start()
            t0 = time.monotonic()
            with patch.object(worker, "emit") as emit:
                worker.run(packet, work, stop_event=stop_event)
            elapsed = time.monotonic() - t0
            self.assertLess(elapsed, 2.0)
            file_events = [c.kwargs for c in emit.call_args_list if c.args == ("file",)]
            self.assertEqual([e["name"] for e in file_events], [sample_sha1])
            kind, details = emit.call_args
            self.assertEqual(kind, ("finished",))
            self.assertTrue(details["ok"])
            self.assertTrue(details["preempted"])


if __name__ == "__main__":
    unittest.main()
