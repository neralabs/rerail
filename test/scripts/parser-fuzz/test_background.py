"""Tests for preemptible background fuzzing (`fuzz-background` and cached builds)."""

import collections
import contextlib
import hashlib
import json
import os
from pathlib import Path
import signal
import sqlite3
import subprocess
import sys
import tempfile
import time
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[3] / "scripts/dev"))

from parser_fuzz import background, build, campaign

FAKE_DRIVER = """#!/usr/bin/env python3
import hashlib, json, os, signal, sys, time
from pathlib import Path

out = Path(os.environ["RERAIL_FUZZ_FINDINGS"])
out.mkdir(parents=True, exist_ok=True)
dialect = os.environ["RERAIL_FUZZ_DIALECT"]
corpus = Path.cwd() / "corpus"
corpus.mkdir(exist_ok=True)
# Write a deterministic corpus entry so we can verify zero-data-loss persistence on preemption.
sample = f"sample-{dialect}-{os.getpid()}".encode()
sample_path = corpus / hashlib.sha1(sample).hexdigest()
sample_tmp = corpus / f".{sample_path.name}.tmp"
sample_tmp.write_bytes(sample)
sample_tmp.replace(sample_path)

stop = False
callbacks = 10
def on_sig(signum, _frame):
    global stop
    stop = True

def write_summary(count):
    tmp = out / ".summary.json.tmp"
    tmp.write_text(json.dumps({"callbacks": count, "differences": 0}))
    tmp.replace(out / "summary.json")

signal.signal(signal.SIGUSR1, on_sig)
signal.signal(signal.SIGTERM, on_sig)
signal.signal(signal.SIGINT, on_sig)

print("#10 INITED cov: 42 ft: 84 corp: 1/10b", flush=True)
write_summary(callbacks)
while not stop:
    callbacks += 1
    write_summary(callbacks)
    time.sleep(0.02)

write_summary(callbacks)
print(f"stat::number_of_executed_units: {callbacks}", flush=True)
sys.exit(0)
"""


def _write_fake_driver(path: Path) -> Path:
    path.write_text(FAKE_DRIVER)
    path.chmod(0o755)
    return path


def _wait_for_summaries(state_dir: Path, attempts: dict[str, int], timeout: float = 10.0) -> None:
    """Wait until each started worker has installed its handlers and published summary.json."""
    expected = [
        state_dir / target / "findings" / str(attempt) / "summary.json"
        for target, attempt in attempts.items()
    ]
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        if all(path.is_file() for path in expected):
            return
        time.sleep(0.01)
    missing = [str(p) for p in expected if not p.is_file()]
    raise AssertionError(f"Timed out waiting for driver summary files: {missing}")


def _fake_seeds(_=None):
    return collections.defaultdict(
        dict,
        {
            "json": {hashlib.sha256(b"{}").hexdigest(): ("seed/json", b"{}")},
            "python": {hashlib.sha256(b"x = 1\n").hexdigest(): ("seed/py", b"x = 1\n")},
            "rust": {hashlib.sha256(b"fn main() {}").hexdigest(): ("seed/rs", b"fn main() {}")},
            "aot-json": {hashlib.sha256(b"[]").hexdigest(): ("seed/aot-json", b"[]")},
        },
    )


class BackgroundFuzzerTest(unittest.TestCase):
    def test_build_cached_copies_out_of_target_reuses_hit_and_prunes_old(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            cache = root / "cache"
            target_bin = root / "target_bin"
            target_bin.write_bytes(b"#!/bin/sh\necho v1\n")
            target_bin.chmod(0o755)
            calls = []

            def fake_build(*, literals=False, stop_event=None):
                calls.append(literals)
                return target_bin, {"rustc": "rustc 1.0", "runtime_sha256": "abc", "instrumented_crates": []}

            with (
                patch.object(build, "build", fake_build),
                patch.object(build, "checkout_revision", return_value="1111111111111111"),
            ):
                b1, m1 = build.build_cached(cache_dir=cache, literals=True)
                self.assertFalse(m1["cached"])
                self.assertTrue(b1.is_file())
                self.assertNotEqual(b1.resolve(), target_bin.resolve())
                # Deleting original target/ binary must not break the cached copy!
                target_bin.unlink()
                b2, m2 = build.build_cached(cache_dir=cache, literals=True)
                self.assertTrue(m2["cached"])
                self.assertEqual(b1, b2)
                self.assertEqual(len(calls), 1)

            # New revisions copy new binaries and prune beyond KEEP_CACHED_BINARIES (2).
            for rev, body in [("2222222222222222", b"#!/bin/sh\necho v2\n"), ("3333333333333333", b"#!/bin/sh\necho v3\n")]:
                target_bin.write_bytes(body)
                target_bin.chmod(0o755)
                time.sleep(0.02)
                with (
                    patch.object(build, "build", fake_build),
                    patch.object(build, "checkout_revision", return_value=rev),
                ):
                    build.build_cached(cache_dir=cache, literals=True)
            kept = [p for p in (cache / "bin").iterdir() if p.is_file() and not p.name.startswith(".")]
            self.assertLessEqual(len(kept), build.KEEP_CACHED_BINARIES)
            # Stale load succeeds only when allow_stale=True.
            with patch.object(build, "checkout_revision", return_value="9999999999999999"):
                self.assertIsNone(build.load_cached_binary(cache_dir=cache, allow_stale=False, literals=True))
                stale = build.load_cached_binary(cache_dir=cache, allow_stale=True, literals=True)
                self.assertIsNotNone(stale)
                self.assertTrue(stale[1]["stale"])

    def test_no_build_exits_75_when_cache_is_empty(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            rc = background.main(
                [
                    "run",
                    "--state",
                    str(root / "state"),
                    "--cache-dir",
                    str(root / "empty-cache"),
                    "--no-build",
                    "--target",
                    "json",
                ]
            )
            self.assertEqual(rc, background.EXIT_NOT_BUILT)

    def test_sigterm_and_killpg_preemption_are_fast_clean_and_resume_turn(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            state = root / "state"
            driver = _write_fake_driver(root / "fake-driver")
            cli = Path(__file__).resolve().parents[3] / "scripts/dev/fuzz-background"

            for use_pgid in (False, True):
                proc = subprocess.Popen(
                    [
                        sys.executable,
                        str(cli),
                        "run",
                        "--state",
                        str(state),
                        "--binary",
                        str(driver),
                        "--workers",
                        "2",
                        "--turn-seconds",
                        "60",
                        "--target",
                        "json",
                        "--target",
                        "python",
                        "--json-events",
                    ],
                    stdout=subprocess.PIPE,
                    stderr=subprocess.PIPE,
                    text=True,
                    start_new_session=True,
                )
                events = []
                started_attempts = {}
                deadline = time.monotonic() + 15.0
                while len(started_attempts) < 2 and time.monotonic() < deadline:
                    line = proc.stdout.readline()
                    if not line:
                        break
                    ev = json.loads(line)
                    events.append(ev)
                    if ev["event"] == "turn_started":
                        started_attempts[ev["target"]] = ev["attempt"]
                self.assertEqual(set(started_attempts), {"json", "python"})
                _wait_for_summaries(state, started_attempts)
                t0 = time.monotonic()
                if use_pgid:
                    os.killpg(proc.pid, signal.SIGTERM)
                else:
                    proc.send_signal(signal.SIGTERM)
                rest_out, err = proc.communicate(timeout=5.0)
                stop_elapsed = time.monotonic() - t0
                self.assertEqual(proc.returncode, 0, msg=f"stderr={err}\nout={rest_out}")
                self.assertLess(stop_elapsed, 2.0, msg=f"Preemption took {stop_elapsed:.3f}s")
                for line in rest_out.splitlines():
                    if line.strip():
                        events.append(json.loads(line))
                self.assertEqual(events[-1]["event"], "stopped")
                self.assertFalse((state / background.RUNNER_STATE).exists())

            # Verify corpus persisted and SQLite attempts were paused cleanly and reused the same turns!
            self.assertTrue(any((state / "json/corpus").iterdir()))
            self.assertTrue(any((state / "python/corpus").iterdir()))
            with contextlib.closing(sqlite3.connect(state / campaign.DB)) as db:
                rows = db.execute("SELECT id, turn, target, state, stats FROM attempts ORDER BY id").fetchall()
            # 2 runs x 2 workers = 4 attempts, all paused cleanly, and the second run resumed turns 0 and 1.
            self.assertEqual(len(rows), 4)
            self.assertTrue(all(r[3] == "paused" for r in rows))
            self.assertEqual({r[1] for r in rows[:2]}, {0, 1})
            self.assertEqual({r[1] for r in rows[2:]}, {0, 1})
            self.assertTrue(all(json.loads(r[4]).get("callbacks", 0) >= 10 for r in rows))

    def test_stop_on_eof_and_stop_subcommand(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            state = root / "state"
            driver = _write_fake_driver(root / "fake-driver")
            cli = Path(__file__).resolve().parents[3] / "scripts/dev/fuzz-background"

            # 1. --stop-on-eof stops promptly when supervisor closes stdin pipe.
            proc = subprocess.Popen(
                [
                    sys.executable,
                    str(cli),
                    "run",
                    "--state",
                    str(state),
                    "--binary",
                    str(driver),
                    "--workers",
                    "1",
                    "--target",
                    "json",
                    "--stop-on-eof",
                    "--json-events",
                ],
                stdin=subprocess.PIPE,
                stdout=subprocess.PIPE,
                stderr=subprocess.PIPE,
                text=True,
            )
            while True:
                ev = json.loads(proc.stdout.readline())
                if ev["event"] == "turn_started":
                    break
            t0 = time.monotonic()
            proc.stdin.close()
            # Python 3.12's Popen.communicate() flushes self.stdin unless cleared after closing.
            proc.stdin = None
            out, err = proc.communicate(timeout=5.0)
            self.assertEqual(proc.returncode, 0, msg=err)
            self.assertLess(time.monotonic() - t0, 2.0)
            last_ev = json.loads(out.strip().splitlines()[-1])
            self.assertEqual(last_ev["reason"], "stdin_eof")

            # 2. `fuzz-background stop` stops a running instance and is idempotent afterward.
            with subprocess.Popen(
                [
                    sys.executable,
                    str(cli),
                    "run",
                    "--state",
                    str(state),
                    "--binary",
                    str(driver),
                    "--workers",
                    "1",
                    "--target",
                    "json",
                    "--json-events",
                ],
                stdout=subprocess.PIPE,
                stderr=subprocess.PIPE,
                text=True,
                start_new_session=True,
            ) as proc2:
                while True:
                    ev = json.loads(proc2.stdout.readline())
                    if ev["event"] == "turn_started":
                        break
                stop_res = subprocess.run(
                    [sys.executable, str(cli), "stop", "--state", str(state), "--json"],
                    capture_output=True,
                    text=True,
                    check=True,
                )
                payload = json.loads(stop_res.stdout)
                self.assertTrue(payload["stopped"])
                self.assertTrue(payload["was_running"])
                self.assertLess(payload["stop_ms"], 2000)
                self.assertEqual(proc2.wait(timeout=5.0), 0)

            # Second stop is an instant no-op.
            stop_again = subprocess.run(
                [sys.executable, str(cli), "stop", "--state", str(state), "--json"],
                capture_output=True,
                text=True,
                check=True,
            )
            self.assertFalse(json.loads(stop_again.stdout)["was_running"])

    def test_sigstop_sigcont_does_not_trigger_idle_timeout(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            state = root / "state"
            driver = _write_fake_driver(root / "fake-driver")
            cli = Path(__file__).resolve().parents[3] / "scripts/dev/fuzz-background"
            with subprocess.Popen(
                [
                    sys.executable,
                    str(cli),
                    "run",
                    "--state",
                    str(state),
                    "--binary",
                    str(driver),
                    "--workers",
                    "1",
                    "--turn-seconds",
                    "30",
                    "--target",
                    "json",
                    "--json-events",
                ],
                stdout=subprocess.PIPE,
                stderr=subprocess.PIPE,
                text=True,
                start_new_session=True,
            ) as proc:
                while True:
                    ev = json.loads(proc.stdout.readline())
                    if ev["event"] == "turn_started":
                        break
                os.killpg(proc.pid, signal.SIGSTOP)
                time.sleep(0.3)
                os.killpg(proc.pid, signal.SIGCONT)
                time.sleep(0.15)
                self.assertIsNone(proc.poll())
                os.killpg(proc.pid, signal.SIGTERM)
                self.assertEqual(proc.wait(timeout=5.0), 0)

    def test_merge_verifies_digests_and_deduplicates(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            src = root / "src"
            dst = root / "dst"
            # Valid corpus + corrupt corpus
            good = b'{"a":1}'
            good_sha1 = hashlib.sha1(good).hexdigest()
            (src / "json/corpus").mkdir(parents=True)
            (src / "json/corpus" / good_sha1).write_bytes(good)
            (src / "json/corpus" / ("0" * 40)).write_bytes(b"corrupt")
            # Valid finding pair + valid crash artifact + corrupt crash artifact
            f_data = b"bad"
            f_sha256 = hashlib.sha256(f_data).hexdigest()
            a_dir = src / "json/findings/1"
            a_dir.mkdir(parents=True)
            (a_dir / f"{f_sha256}.input").write_bytes(f_data)
            (a_dir / f"{f_sha256}.diagnostic").write_text("mismatch")
            c_data = b"crash!"
            c_sha1 = hashlib.sha1(c_data).hexdigest()
            (a_dir / f"crash-{c_sha1}").write_bytes(c_data)
            (a_dir / f"crash-{'1' * 40}").write_bytes(b"bad-artifact")

            rc = background.main(["merge", "--from", str(src), "--to", str(dst), "--json"])
            self.assertEqual(rc, 0)
            self.assertEqual((dst / "json/corpus" / good_sha1).read_bytes(), good)
            self.assertFalse((dst / "json/corpus" / ("0" * 40)).exists())
            merged_dirs = list((dst / "json/findings").glob("merged-*-1"))
            self.assertEqual(len(merged_dirs), 1)
            self.assertEqual((merged_dirs[0] / f"{f_sha256}.input").read_bytes(), f_data)
            self.assertEqual((merged_dirs[0] / f"crash-{c_sha1}").read_bytes(), c_data)
            self.assertFalse((merged_dirs[0] / f"crash-{'1' * 40}").exists())

    def test_idle_mode_exports_findings_corpus_summary_ingests_in_and_stops_on_shutdown(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            work = root / "work"
            (work / "in/json/corpus").mkdir(parents=True)
            pushed = b'{"pushed": true}'
            pushed_sha1 = hashlib.sha1(pushed).hexdigest()
            (work / "in/json/corpus" / pushed_sha1).write_bytes(pushed)

            driver = _write_fake_driver(root / "fake-driver")
            cli = Path(__file__).resolve().parents[3] / "scripts/dev/fuzz-background"
            env = dict(
                os.environ,
                RERAIL_FARM_IDLE="1",
                RERAIL_FARM_IDLE_DIR=str(work),
                RERAIL_FARM_IDLE_HOST_CORES="8",
            )
            with subprocess.Popen(
                [
                    sys.executable,
                    str(cli),
                    "idle",
                    "--binary",
                    str(driver),
                    "--turn-seconds",
                    "60",
                    "--target",
                    "json",
                    "--target",
                    "python",
                    "--target",
                    "rust",
                    "--export-corpus",
                    "--json-events",
                ],
                env=env,
                stdout=subprocess.PIPE,
                stderr=subprocess.PIPE,
                text=True,
                start_new_session=True,
            ) as proc:
                started_ev = json.loads(proc.stdout.readline())
                self.assertEqual(started_ev["event"], "started")
                # 8 host cores -> auto workers = 4, capped to 3 eligible targets.
                self.assertEqual(started_ev["workers"], 3)
                started_attempts = {}
                while len(started_attempts) < 3:
                    ev = json.loads(proc.stdout.readline())
                    if ev["event"] == "turn_started":
                        started_attempts[ev["target"]] = ev["attempt"]
                self.assertEqual(set(started_attempts), {"json", "python", "rust"})
                _wait_for_summaries(work / "state", started_attempts)
                # Farm idle-shutdown writes `work/shutdown` alongside SIGTERM.
                (work / "shutdown").write_text(f"{time.time()}\n")
                out, err = proc.communicate(timeout=5.0)
                self.assertEqual(proc.returncode, 0, msg=err)
                last = json.loads(out.strip().splitlines()[-1])
                self.assertEqual(last["reason"], "shutdown")

            # Verify pushed corpus was ingested into state/json/corpus.
            self.assertEqual((work / "state/json/corpus" / pushed_sha1).read_bytes(), pushed)
            # Verify work/out/ has exported corpus + summary.json, and NO SQLite DB files!
            self.assertTrue((work / "out/summary.json").is_file())
            self.assertFalse((work / "out/campaign.sqlite3").exists())
            summary = json.loads((work / "out/summary.json").read_bytes())
            self.assertEqual(summary["workers"], 3)
            self.assertEqual(summary["turns_paused"], 3)
            self.assertTrue(any((work / "out/json/corpus").iterdir()))
            self.assertTrue(any((work / "out/python/corpus").iterdir()))

            # Test `fuzz-background collect` merges pulled multi-host outputs into a central campaign dir.
            idle_root = root / "pulled"
            (idle_root / "host-a").mkdir(parents=True)
            for item in (work / "out").rglob("*"):
                if item.is_file():
                    rel = item.relative_to(work / "out")
                    dest = idle_root / "host-a" / rel
                    dest.parent.mkdir(parents=True, exist_ok=True)
                    dest.write_bytes(item.read_bytes())
            central = root / "central"
            res = subprocess.run(
                [sys.executable, str(cli), "collect", "--idle-dir", str(idle_root), "--to", str(central), "--json"],
                capture_output=True,
                text=True,
                check=True,
            )
            collected = json.loads(res.stdout)
            self.assertEqual(len(collected["hosts"]), 1)
            self.assertGreaterEqual(collected["corpus_added"], 3)
            self.assertEqual((central / "json/corpus" / pushed_sha1).read_bytes(), pushed)

            # Default `idle` (without --export-corpus) must prune legacy `out/*/corpus` hardlinks
            # while preserving `state/*/corpus` and continuing to export `summary.json`.
            with subprocess.Popen(
                [
                    sys.executable,
                    str(cli),
                    "idle",
                    "--work",
                    str(work),
                    "--binary",
                    str(driver),
                    "--no-diversify",
                    "--target",
                    "json",
                    "--json-events",
                ],
                env=env,
                stdout=subprocess.PIPE,
                stderr=subprocess.PIPE,
                text=True,
                start_new_session=True,
            ) as proc2:
                started_ev2 = json.loads(proc2.stdout.readline())
                self.assertEqual(started_ev2["event"], "started")
                (work / "shutdown").write_text(f"{time.time()}\n")
                _, err2 = proc2.communicate(timeout=5.0)
                self.assertEqual(proc2.returncode, 0, msg=err2)
            self.assertFalse((work / "out/json/corpus").exists())
            self.assertFalse((work / "out/python/corpus").exists())
            self.assertTrue((work / "out/summary.json").is_file())
            self.assertEqual((work / "state/json/corpus" / pushed_sha1).read_bytes(), pushed)

    def test_killpg_sigterm_race_marks_rc72_worker_paused_not_failed(self):
        """A libFuzzer child exiting with rc=72 on group SIGTERM must pause, never fail."""
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            state_dir = root / "state"
            # Fake driver that exits immediately with libFuzzer's InterruptExitCode (72) on SIGTERM.
            driver = root / "fake_rc72.py"
            driver.write_text(
                "#!/usr/bin/env python3\n"
                "import json, os, signal, sys, time\n"
                "from pathlib import Path\n"
                "out = Path(os.environ['RERAIL_FUZZ_FINDINGS'])\n"
                "out.mkdir(parents=True, exist_ok=True)\n"
                "signal.signal(signal.SIGTERM, lambda *_: sys.exit(72))\n"
                "tmp = out / '.summary.json.tmp'\n"
                "tmp.write_text(json.dumps({'callbacks': 5, 'differences': 0}))\n"
                "tmp.replace(out / 'summary.json')\n"
                "print('#5 INITED cov: 12 ft: 20 corp: 1/5b', flush=True)\n"
                "while True:\n"
                "    time.sleep(0.02)\n"
            )
            driver.chmod(0o755)
            cli = Path(__file__).resolve().parents[3] / "scripts/dev/fuzz-background"
            with subprocess.Popen(
                [
                    sys.executable,
                    str(cli),
                    "run",
                    "--state",
                    str(state_dir),
                    "--binary",
                    str(driver),
                    "--workers",
                    "1",
                    "--turn-seconds",
                    "60",
                    "--target",
                    "json",
                    "--json-events",
                ],
                stdout=subprocess.PIPE,
                stderr=subprocess.PIPE,
                text=True,
                start_new_session=True,
            ) as proc:
                # Wait until the worker installs its SIGTERM handler, then signal the process group.
                attempt = None
                while True:
                    line = proc.stdout.readline()
                    self.assertTrue(line)
                    ev = json.loads(line)
                    if ev.get("event") == "turn_started":
                        attempt = ev["attempt"]
                        break
                _wait_for_summaries(state_dir, {"json": attempt})
                os.killpg(proc.pid, signal.SIGTERM)
                out, err = proc.communicate(timeout=5.0)
                self.assertEqual(proc.returncode, 0, msg=err)

            db = sqlite3.connect(state_dir / "campaign.sqlite3")
            states = [row[0] for row in db.execute("SELECT state FROM attempts").fetchall()]
            db.close()
            self.assertEqual(states, ["paused"])

    def test_fuzz_mapped_cli_defaults_to_mapped_targets_and_16k_max_len(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            state_dir = root / "state"
            driver = root / "fake_mapped_fuzzer"
            driver.write_text(
                "#!/usr/bin/env python3\n"
                "import json, os, sys\n"
                "from pathlib import Path\n"
                "out = Path(os.environ['RERAIL_FUZZ_FINDINGS'])\n"
                "out.mkdir(parents=True, exist_ok=True)\n"
                "(out / 'summary.json').write_text(json.dumps({'callbacks': 4, 'differences': 0}))\n"
                "print('#4 DONE cov: 9 ft: 12 corp: 1/4b', flush=True)\n"
            )
            driver.chmod(0o755)
            cli = Path(__file__).resolve().parents[3] / "scripts/dev/fuzz-mapped"
            result = subprocess.run(
                [
                    sys.executable,
                    str(cli),
                    "run",
                    "--state",
                    str(state_dir),
                    "--binary",
                    str(driver),
                    "--workers",
                    "1",
                    "--turn-seconds",
                    "1",
                    "--max-seconds",
                    "0.4",
                    "--json-events",
                ],
                text=True,
                capture_output=True,
                timeout=10.0,
            )
            self.assertEqual(result.returncode, 0, msg=result.stderr)
            db = sqlite3.connect(state_dir / "campaign.sqlite3")
            cfg = json.loads(db.execute("SELECT config FROM settings WHERE id=1").fetchone()[0])
            db.close()
            self.assertEqual(
                cfg["targets"],
                ["mapped-tape-f17p", "mapped-tape-f17l", "mapped-tape-f17", "mapped-tape-f16", "mapped-tape-f16z", "mapped-aux-newlines", "mapped-blocks"],
            )
            self.assertEqual(cfg["max_len"], 16384)


if __name__ == "__main__":
    unittest.main()
