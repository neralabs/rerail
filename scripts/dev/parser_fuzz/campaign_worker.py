"""Run one preemptible libFuzzer turn and stream corpus additions to the campaign."""

import base64
import collections
import contextlib
import hashlib
import json
import os
from pathlib import Path
import re
import signal
import subprocess
import sys
import tempfile
import threading
import time
import zipfile

from build import TEST, StopSignal, build

PREFIX = "RERAIL_FUZZ_EVENT "
IDLE_SECONDS = 600
POLL_SECONDS = 0.25
CHECKPOINT_SECONDS = 5.0
GRACE_SECONDS = 1.5
TERM_GRACE_SECONDS = 0.3
MAX_TICK_SECONDS = 2.0
LIBFUZZER_ARTIFACT = re.compile(r"^(crash|oom|timeout|slow-unit)-([a-f0-9]{40})$")
FINDING_FILE = re.compile(r"^[a-f0-9]{64}\.(input|diagnostic)$")
INPUT_TIMEOUT_SECONDS = 5
RSS_LIMIT_MB = 2048


def emit(kind, **values):
    print(PREFIX + json.dumps(dict(kind=kind, **values), separators=(",", ":")), flush=True)


def stop_driver(proc, *, grace=GRACE_SECONDS, term_grace=TERM_GRACE_SECONDS):
    """Gracefully stop a libFuzzer child within a bounded time budget."""
    if proc.poll() is not None:
        return proc.returncode
    with contextlib.suppress(ProcessLookupError):
        proc.send_signal(signal.SIGUSR1)
    deadline = time.monotonic() + grace
    while proc.poll() is None and time.monotonic() < deadline:
        time.sleep(min(0.05, max(0.005, deadline - time.monotonic())))
    if proc.poll() is None:
        with contextlib.suppress(ProcessLookupError):
            proc.terminate()
        try:
            proc.wait(timeout=term_grace)
        except subprocess.TimeoutExpired:
            with contextlib.suppress(ProcessLookupError):
                proc.kill()
            proc.wait()
    return proc.returncode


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
    stats = {}
    if summary.exists():
        with contextlib.suppress(OSError, ValueError):
            stats = json.loads(summary.read_bytes())
    combined = {**coverage, **stats}
    if "executions" in combined:
        combined["callbacks"] = max(combined.get("callbacks", 0), combined["executions"])
    emit("checkpoint", seconds=int(elapsed), stats=combined)
    return combined


def _drain_log(log, tail, coverage, inited):
    for line in log:
        tail.append(line.rstrip()[:1024])
        match = re.search(r"cov:\s*(\d+)\s+ft:\s*(\d+)", line)
        if match:
            coverage.update(edges=int(match[1]), features=int(match[2]))
        if match := re.search(r"stat::number_of_executed_units:\s*(\d+)", line):
            coverage["executions"] = int(match[1])
        if not inited and re.match(r"#\d+\s+INITED\b", line):
            inited = True
            coverage["initial_callbacks"] = int(line[1:].split()[0])
    return inited


def _distill_corpus(binary, work, spec, stop_event):
    merged = work / "merged"
    merged.mkdir(exist_ok=True)
    merge_opts = [
        "fuzz-parsers",
        "-merge=1",
        "-handle_term=1",
        "-handle_int=1",
        "-handle_usr1=1",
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
    proc = subprocess.Popen(
        ["nice", "-n", "19", str(binary), "--exact", TEST, "--ignored", "--nocapture"],
        env=merge_env,
        cwd=work,
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
    )
    try:
        while proc.poll() is None:
            if stop_event.is_set():
                stop_driver(proc, grace=0.5, term_grace=0.25)
                return False
            try:
                proc.wait(timeout=0.1)
            except subprocess.TimeoutExpired:
                pass
    finally:
        if proc.poll() is None:
            stop_driver(proc, grace=0.5, term_grace=0.25)
    if proc.returncode == 0 and any(merged.iterdir()):
        kept = {p.name for p in merged.iterdir() if p.is_file()}
        for old in list((work / "corpus").iterdir()):
            if old.is_file() and old.name not in kept:
                old.unlink()
        for new in merged.iterdir():
            dest = work / "corpus" / new.name
            if new.is_file() and not dest.exists():
                dest.write_bytes(new.read_bytes())
        emit("distilled", kept=len(kept))
    return True


def run(packet, work, stop_event=None):
    stop_event = stop_event or threading.Event()
    with zipfile.ZipFile(packet) as z:
        z.extractall(work)  # The coordinator constructs this archive from content-addressed local files.
    spec = json.loads((work / "turn.json").read_bytes())
    for name in ("corpus", "seeds", "findings"):
        (work / name).mkdir(exist_ok=True)
    prebuilt = spec.get("binary") or os.environ.get("RERAIL_FUZZ_BINARY")
    if prebuilt and Path(prebuilt).is_file() and os.access(prebuilt, os.X_OK):
        binary = Path(prebuilt)
        emit(
            "built",
            cached=True,
            rustc=spec.get("rustc", "prebuilt"),
            runtime_sha256=spec.get("runtime_sha256", "prebuilt"),
        )
    else:
        try:
            binary, meta = build(literals=spec["literals"], stop_event=stop_event)
        except TypeError:
            binary, meta = build(literals=spec["literals"])
        if binary is None or stop_event.is_set():
            emit("finished", ok=True, preempted=True, exit=0, detail=[])
            return
        emit("built", rustc=meta["rustc"], runtime_sha256=meta["runtime_sha256"])
    known = {("corpus", p.name) for p in (work / "corpus").iterdir()}
    options = [
        "fuzz-parsers",
        "-print_final_stats=1",
        "-shuffle=0",
        "-handle_term=1",
        "-handle_int=1",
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
        if not _distill_corpus(binary, work, spec, stop_event):
            emit("finished", ok=True, preempted=True, exit=0, detail=[])
            return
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
        inited = False
        stopping = False
        preempted = False
        active_elapsed = 0.0
        active_idle = 0.0
        stopping_elapsed = 0.0
        last_callbacks = 0
        last_tick = time.monotonic()
        last_snapshot = last_tick
        tail = collections.deque(maxlen=12)
        coverage = {}
        stats = {}
        try:
            while True:
                if stop_event.is_set():
                    preempted = True
                    stop_driver(proc)
                    inited = _drain_log(log, tail, coverage, inited)
                    stats = snapshot(work, known, active_elapsed, coverage)
                    break
                try:
                    proc.wait(timeout=POLL_SECONDS)
                except subprocess.TimeoutExpired:
                    pass
                now = time.monotonic()
                # Bound per-tick delta so SIGSTOP/SIGCONT pauses never trigger idle kills
                # or falsely consume the active fuzzing turn budget.
                dt = min(max(0.0, now - last_tick), MAX_TICK_SECONDS)
                last_tick = now
                inited = _drain_log(log, tail, coverage, inited)
                if inited:
                    active_elapsed += dt
                if stopping:
                    stopping_elapsed += dt
                exited = proc.poll() is not None
                should_snapshot = exited or (now - last_snapshot >= CHECKPOINT_SECONDS) or (active_idle + dt >= IDLE_SECONDS)
                if should_snapshot:
                    stats = snapshot(work, known, active_elapsed, coverage)
                    last_snapshot = now
                if exited:
                    break
                if stop_event.is_set():
                    continue
                callbacks = stats.get("callbacks", 0)
                if callbacks > last_callbacks:
                    last_callbacks = callbacks
                    active_idle = 0.0
                else:
                    active_idle += dt
                    if active_idle >= IDLE_SECONDS:
                        tail.append(f"The fuzz callback count did not advance for {IDLE_SECONDS} seconds.")
                        break
                if not stopping and active_elapsed >= spec["seconds"]:
                    with contextlib.suppress(ProcessLookupError):
                        proc.send_signal(signal.SIGUSR1)
                    stopping = True
                    stopping_elapsed = 0.0
                elif stopping and stopping_elapsed > IDLE_SECONDS:
                    tail.append("The driver did not finish within ten minutes of its graceful-stop signal.")
                    break
            ok = preempted or (
                proc.returncode == 0
                and stopping
                and active_elapsed >= spec["seconds"]
                and stats.get("callbacks", 0) > 0
                and "edges" in coverage
            )
            emit("finished", ok=ok, preempted=preempted, exit=proc.returncode, detail=[] if ok else list(tail))
        finally:
            if proc.poll() is None:
                stop_driver(proc, grace=0.5, term_grace=0.25)


def _watch_stdin_eof(stop_event):
    try:
        while sys.stdin.buffer.read(1):
            pass
    except OSError:
        pass
    stop_event.set()


if __name__ == "__main__":
    stop_event = StopSignal()

    def stop(signum, frame):
        stop_event.set(f"signal:{signum}")

    signal.signal(signal.SIGTERM, stop)
    signal.signal(signal.SIGINT, stop)
    signal.signal(signal.SIGHUP, stop)
    if os.environ.get("RERAIL_FUZZ_STOP_ON_EOF") == "1":
        threading.Thread(target=_watch_stdin_eof, args=(stop_event,), daemon=True).start()
    try:
        with tempfile.TemporaryDirectory(prefix="rerail-fuzz-turn-") as tmp:
            run(Path(sys.argv[1]), Path(tmp), stop_event=stop_event)
    finally:
        stop_event.close()
