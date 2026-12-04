"""Run one uninterrupted libFuzzer turn and stream corpus additions to the campaign."""

import base64
import collections
import hashlib
import json
import os
from pathlib import Path
import re
import signal
import subprocess
import sys
import tempfile
import time
import zipfile

from build import TEST, build

PREFIX = "RERAIL_FUZZ_EVENT "
IDLE_SECONDS = 600
LIBFUZZER_ARTIFACT = re.compile(r"^(crash|oom|timeout|slow-unit)-([a-f0-9]{40})$")
FINDING_FILE = re.compile(r"^[a-f0-9]{64}\.(input|diagnostic)$")
INPUT_TIMEOUT_SECONDS = 5
RSS_LIMIT_MB = 2048


def emit(kind, **values):
    print(PREFIX + json.dumps(dict(kind=kind, **values), separators=(",", ":")), flush=True)


def snapshot(work, known, elapsed, coverage):
    for directory in ("corpus", "findings"):
        for path in (work / directory).iterdir():
            if not path.is_file():
                continue
            key = (directory, path.name)
            if key in known:
                continue
            if directory == "findings":
                artifact = LIBFUZZER_ARTIFACT.fullmatch(path.name)
                if not artifact and not FINDING_FILE.fullmatch(path.name):
                    continue
                data = path.read_bytes()
                if artifact:
                    if hashlib.sha1(data).hexdigest() != artifact.group(2):
                        continue  # libFuzzer can still be writing this artifact.
                elif not path.with_suffix(".input").is_file():
                    continue
            else:
                data = path.read_bytes()
                if hashlib.sha1(data).hexdigest() != path.name:
                    continue  # libFuzzer can still be writing this entry.
            emit("file", directory=directory, name=path.name, data=base64.b64encode(data).decode())
            known.add(key)
    summary = work / "findings/summary.json"
    stats = json.loads(summary.read_bytes()) if summary.exists() else {}
    emit("checkpoint", seconds=int(elapsed), stats={**coverage, **stats})
    return stats


def run(packet, work):
    with zipfile.ZipFile(packet) as z:
        z.extractall(work)  # The coordinator constructs this archive from content-addressed local files.
    spec = json.loads((work / "turn.json").read_bytes())
    for name in ("corpus", "seeds", "findings"):
        (work / name).mkdir(exist_ok=True)
    binary, meta = build(literals=spec["literals"])
    emit("built", rustc=meta["rustc"], runtime_sha256=meta["runtime_sha256"])
    known = {("corpus", p.name) for p in (work / "corpus").iterdir()}
    options = [
        "fuzz-parsers",
        "-print_final_stats=1",
        "-shuffle=0",
        "-handle_usr1=1",
        f"-timeout={spec.get('input_timeout', INPUT_TIMEOUT_SECONDS)}",
        f"-rss_limit_mb={spec.get('rss_limit_mb', RSS_LIMIT_MB)}",
        "-artifact_prefix=findings/",
        f"-seed={spec['seed']}",
        f"-max_len={spec['max_len']}",
    ]
    if (work / "dict.txt").is_file():
        options.append("-dict=dict.txt")
    # Periodic corpus distillation (-merge=1) keeps the smallest edge-covering inputs so
    # INITED startup stays fast over multi-week campaigns.
    if spec.get("distill") and any((work / "corpus").iterdir()):
        merged = work / "merged"
        merged.mkdir(exist_ok=True)
        merge_opts = [
            "fuzz-parsers",
            "-merge=1",
            f"-timeout={spec.get('input_timeout', INPUT_TIMEOUT_SECONDS)}",
            f"-rss_limit_mb={spec.get('rss_limit_mb', RSS_LIMIT_MB)}",
            f"-max_len={spec['max_len']}",
            str(merged),
            "corpus",
            "seeds",
        ]
        merge_env = dict(
            os.environ,
            RERAIL_FUZZ_DIALECT=spec["target"],
            RERAIL_FUZZ_FINDINGS=str(work / "findings"),
            RERAIL_LIBFUZZER_ARGS=json.dumps(merge_opts),
            RERAIL_FUZZ_TREE_TIER=str(spec["tier"]),
            RERAIL_TEST_TIMEOUT="0",
        )
        res = subprocess.run(
            ["nice", "-n", "19", str(binary), "--exact", TEST, "--ignored", "--nocapture"],
            env=merge_env,
            cwd=work,
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
        )
        if res.returncode == 0 and any(merged.iterdir()):
            kept = {p.name for p in merged.iterdir() if p.is_file()}
            for old in list((work / "corpus").iterdir()):
                if old.is_file() and old.name not in kept:
                    old.unlink()
            for new in merged.iterdir():
                dest = work / "corpus" / new.name
                if new.is_file() and not dest.exists():
                    dest.write_bytes(new.read_bytes())
            emit("distilled", kept=len(kept))
    options.extend(["corpus", "seeds"])
    env = dict(
        os.environ,
        RERAIL_FUZZ_DIALECT=spec["target"],
        RERAIL_FUZZ_FINDINGS=str(work / "findings"),
        RERAIL_LIBFUZZER_ARGS=json.dumps(options),
        RERAIL_FUZZ_HEARTBEAT="1",
        RERAIL_FUZZ_TREE_TIER=str(spec["tier"]),
        # This process has its own progress watchdog. Its corpus replay plus mutation
        # budget can exceed libtest's process-wide wall-clock limit on a healthy turn.
        RERAIL_TEST_TIMEOUT="0",
    )
    command = ["nice", "-n", "19", str(binary), "--exact", TEST, "--ignored", "--nocapture"]
    log_path = work / "driver.log"
    with log_path.open("wb") as output, log_path.open(errors="replace") as log:
        proc = subprocess.Popen(command, env=env, cwd=work, stdout=output, stderr=subprocess.STDOUT)
        started = None
        stopping = False
        last_callbacks = 0
        last_progress = time.monotonic()
        tail = collections.deque(maxlen=12)
        coverage = {}
        try:
            while True:
                try:
                    proc.wait(timeout=5)
                except subprocess.TimeoutExpired:
                    pass
                for line in log:
                    tail.append(line.rstrip()[:1024])
                    match = re.search(r"cov:\s*(\d+)\s+ft:\s*(\d+)", line)
                    if match:
                        coverage.update(edges=int(match[1]), features=int(match[2]))
                    if match := re.search(r"stat::number_of_executed_units:\s*(\d+)", line):
                        coverage["executions"] = int(match[1])
                    if started is None and re.match(r"#\d+\s+INITED\b", line):
                        started = time.monotonic()
                        coverage["initial_callbacks"] = int(line[1:].split()[0])
                elapsed = time.monotonic() - started if started is not None else 0
                stats = snapshot(work, known, elapsed, coverage)
                if proc.poll() is not None:
                    break
                callbacks = stats.get("callbacks", 0)
                now = time.monotonic()
                if callbacks > last_callbacks:
                    last_callbacks = callbacks
                    last_progress = now
                elif now - last_progress >= IDLE_SECONDS:
                    tail.append(f"The fuzz callback count did not advance for {IDLE_SECONDS} seconds.")
                    break
                if not stopping and elapsed >= spec["seconds"]:
                    proc.send_signal(signal.SIGUSR1)
                    stopping = True
                elif stopping and elapsed > spec["seconds"] + IDLE_SECONDS:
                    tail.append("The driver did not finish within ten minutes of its graceful-stop signal.")
                    break
            ok = (
                proc.returncode == 0
                and stopping
                and elapsed >= spec["seconds"]
                and stats.get("callbacks", 0) > 0
                and "edges" in coverage
            )
            emit("finished", ok=ok, exit=proc.returncode, detail=[] if ok else list(tail))
        finally:
            if proc.poll() is None:
                proc.terminate()
                try:
                    proc.wait(timeout=5)
                except subprocess.TimeoutExpired:
                    proc.kill()
                    proc.wait()


if __name__ == "__main__":

    def stop(signum, frame):
        raise SystemExit(128 + signum)

    signal.signal(signal.SIGTERM, stop)
    signal.signal(signal.SIGHUP, stop)
    with tempfile.TemporaryDirectory(prefix="rerail-fuzz-turn-") as tmp:
        run(Path(sys.argv[1]), Path(tmp))
