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
