"""Preemptible, low-latency background parser fuzzer designed for build-farm scheduling."""

import argparse
import collections
import contextlib
import dataclasses
import fcntl
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import signal
import socket
import sqlite3
import subprocess
import sys
import threading
import time

from . import campaign
from .build import (
    TEST,
    StopSignal,
    build_cached,
    checkout_revision,
    default_cache_dir,
    load_cached_binary,
)
from .dictionaries import build_dictionary
from .seeds import load_seeds, seed_sources_stamp

EXIT_OK = 0
EXIT_LOCK_BUSY = 73
EXIT_NOT_BUILT = 75

POLL_SECONDS = 0.05
CHECKPOINT_SECONDS = 5.0
IDLE_SECONDS = 600.0
MAX_TICK_SECONDS = 2.0
DEFAULT_STOP_GRACE = 1.5
TERM_GRACE_SECONDS = 0.25
INPUT_TIMEOUT_SECONDS = 5
RSS_LIMIT_MB = 2048
IDLE_RSS_LIMIT_MB = 1024
DEFAULT_IDLE_RESULTS_ROOT = Path.home() / ".local/state/rerail-farm/idle"

FINDING_FILE = re.compile(r"^[a-f0-9]{64}\.(input|diagnostic)$")
CORPUS_FILE = re.compile(r"^[a-f0-9]{40}$")
RUNNER_STATE = "runner.json"
STOP_REQUEST = "stop.request"
PAUSE_REQUEST = "pause.request"


@dataclasses.dataclass
class WorkerSlot:
    slot: int
    attempt: int
    turn: int
    target: str
    tier: int
    budget_seconds: int
    findings_dir: Path
    log_path: Path
    proc: subprocess.Popen
    log_out: object
    log_in: object
    tail: collections.deque = dataclasses.field(default_factory=lambda: collections.deque(maxlen=12))
    coverage: dict = dataclasses.field(default_factory=dict)
    stats: dict = dataclasses.field(default_factory=dict)
    inited: bool = False
    stopping: bool = False
    active_elapsed: float = 0.0
    active_idle: float = 0.0
    stopping_elapsed: float = 0.0
    last_callbacks: int = 0
    last_tick: float = dataclasses.field(default_factory=time.monotonic)
    last_checkpoint: float = dataclasses.field(default_factory=time.monotonic)
    fail_reason: str | None = None

    def close_logs(self):
        with contextlib.suppress(OSError):
            self.log_in.close()
        with contextlib.suppress(OSError):
            self.log_out.close()


def _emit(json_events, event, **fields):
    if json_events:
        print(json.dumps({"event": event, "ts": round(time.time(), 3), **fields}, separators=(",", ":")), flush=True)
        return
    if event == "started":
        print(
            f"Background fuzzer started (pid={fields['pid']}, workers={fields['workers']}, "
            f"rev={fields['revision'][:10]}, targets={fields['targets']})",
            flush=True,
        )
    elif event == "turn_started":
        print(
            f"[slot {fields['slot']}] Turn {fields['turn']} attempt {fields['attempt']} "
            f"{fields['target']} ({fields['seconds']}s, tier {fields['tier']})",
            flush=True,
        )
    elif event == "turn_finished":
        print(
            f"[slot {fields['slot']}] Finished {fields['target']} ({fields['state']}, "
            f"{fields['seconds']}s, edges={fields.get('edges', 0)}, cb={fields.get('callbacks', 0)}, "
            f"diff={fields.get('differences', 0)})",
            flush=True,
        )
    elif event == "stopped":
        print(
            f"Background fuzzer stopped ({fields['reason']} in {fields['stop_ms']}ms; "
            f"completed={fields['turns_completed']}, paused={fields['turns_paused']})",
            flush=True,
        )


def _apply_low_priority(nice_level):
    if nice_level > 0:
        with contextlib.suppress(OSError):
            current = os.nice(0)
            if current < nice_level:
                os.nice(nice_level - current)
    if sys.platform.startswith("linux") and shutil.which("ionice"):
        with contextlib.suppress(OSError, subprocess.SubprocessError):
            subprocess.run(
                ["ionice", "-c", "3", "-p", str(os.getpid())],
                stdout=subprocess.DEVNULL,
                stderr=subprocess.DEVNULL,
                timeout=1.0,
            )


def _watch_stdin_eof(stop_event, reason_box):
    try:
        while sys.stdin.buffer.read(1):
            pass
    except OSError:
        pass
    reason_box.setdefault("reason", "stdin_eof")
    stop_event.set()


def _pid_alive(pid):
    if not isinstance(pid, int) or pid <= 0:
        return False
    try:
        os.kill(pid, 0)
        return True
    except ProcessLookupError:
        return False
    except PermissionError:
        return True


def _is_state_locked(state_dir):
    if not state_dir.is_dir():
        return False
    fd = os.open(state_dir, os.O_RDONLY)
    try:
        try:
            fcntl.flock(fd, fcntl.LOCK_SH | fcntl.LOCK_NB)
            return False
        except BlockingIOError:
            return True
    finally:
        os.close(fd)


def _default_cpu_targets(seeds_map, suite="all"):
    """Return pure-CPU libFuzzer targets in priority order for `suite` (`all`, `parser`, `mapped`)."""
    if suite == "mapped":
        return [t for t in campaign.MAPPED_TARGETS if t in seeds_map]
    first = [
        "tree-rr",
        "python",
        "tree-json",
        "java",
        "tree-rust",
        "tape",
        *campaign.AOT_TARGETS,
        *campaign.MAPPED_TARGETS,
        "rr",
        "tree-python",
        "json",
        "tree-java",
        "rust",
    ]
    excluded = set(campaign.READERS)
    if suite == "parser":
        excluded |= set(campaign.MAPPED_TARGETS)
    all_cpu = [t for t in seeds_map if t not in excluded]
    ordered = [t for t in first if t in seeds_map and t not in excluded]
    ordered.extend(sorted(set(all_cpu) - set(ordered)))
    return ordered


def _all_seeds_with_trees(loader):
    seeds = loader(None)
    for label in campaign.TREES:
        recipes = [
            bytes([family, a, b, b, a])
            for family in range(4)
            for a, b in [(0, 0), (15, 0), (255, 1), (255, 255)]
        ]
        seeds["tree-" + label] = {
            hashlib.sha256(r).hexdigest(): ("expression tree recipe", r) for r in recipes
        }
    return seeds


def _materialize_target(state_dir, target, target_seeds):
    base = state_dir / target
    (base / "corpus").mkdir(parents=True, exist_ok=True)
    seeds_dir = base / "seeds"
    seeds_dir.mkdir(parents=True, exist_ok=True)
    manifest = []
    for digest, (origin, data) in sorted(target_seeds.items()):
        dest = seeds_dir / digest
        if not dest.exists():
            campaign.atomic(dest, data)
        manifest.append(dict(sha256=digest, origin=origin, bytes=len(data)))
    campaign.atomic(base / "seeds.json", json.dumps(manifest).encode("utf-8"))
    if target.startswith("aot-"):
        src_corpus = state_dir / target.split("-", 1)[1] / "corpus"
        if src_corpus.is_dir():
            for path in src_corpus.iterdir():
                if path.is_file() and not path.name.startswith("."):
                    data = path.read_bytes()
                    dest = base / "corpus" / hashlib.sha1(data).hexdigest()
                    if not dest.exists():
                        campaign.atomic(dest, data)


def _host_hash():
    return int(hashlib.sha256(socket.gethostname().encode("utf-8")).hexdigest()[:12], 16)


def _host_tag():
    return f"{_host_hash():012x}"[:8]


def _auto_workers():
    raw = os.environ.get("RERAIL_FARM_IDLE_HOST_CORES")
    try:
        cores = int(raw) if raw else (os.cpu_count() or 2)
    except ValueError:
        cores = os.cpu_count() or 2
    if cores <= 1:
        return 1
    return max(2, min(cores // 2, 8))


def _link_or_copy(src: Path, dst: Path):
    if dst.exists():
        return False
    dst.parent.mkdir(parents=True, exist_ok=True)
    try:
        os.link(src, dst)
        return True
    except FileExistsError:
        return False
    except OSError:
        campaign.atomic(dst, src.read_bytes())
        return True


def _prune_exported_corpora(export_dir: Path):
    """Remove previously exported `out/<target>/corpus` hardlink trees without touching `state/`."""
    if export_dir is None or not export_dir.is_dir():
        return 0
    removed = 0
    for target_dir in export_dir.iterdir():
        if not target_dir.is_dir() or target_dir.name.startswith("."):
            continue
        corpus_dir = target_dir / "corpus"
        if corpus_dir.is_dir():
            with contextlib.suppress(OSError):
                shutil.rmtree(corpus_dir)
                removed += 1
    return removed


def _export_target_outputs(
    state_dir: Path,
    export_dir: Path,
    host_tag: str,
    slot,
    exported_corpus,
    *,
    export_corpus: bool = False,
):
    """Export newly discovered immutable findings (and optionally corpus entries) into `work/out/` for `idle pull`."""
    if export_dir is None:
        return 0, 0
    target = slot.target
    corpus_added = 0
    findings_added = 0

    if export_corpus:
        src_corpus = state_dir / target / "corpus"
        dst_corpus = export_dir / target / "corpus"
        seen = exported_corpus.get(target)
        if seen is None:
            seen = (
                {p.name for p in dst_corpus.iterdir() if p.is_file() and not p.name.startswith(".")}
                if dst_corpus.is_dir()
                else set()
            )
            exported_corpus[target] = seen

        if src_corpus.is_dir():
            for path in src_corpus.iterdir():
                if not path.is_file() or path.name in seen or not CORPUS_FILE.fullmatch(path.name):
                    continue
                try:
                    data = path.read_bytes()
                except OSError:
                    continue
                if hashlib.sha1(data).hexdigest() != path.name:
                    continue  # Still being written by libFuzzer.
                if _link_or_copy(path, dst_corpus / path.name):
                    corpus_added += 1
                seen.add(path.name)

    if slot.findings_dir.is_dir():
        dst_findings = export_dir / target / "findings" / f"{host_tag}-{slot.attempt}"
        for path in slot.findings_dir.iterdir():
            if not path.is_file() or path.name.startswith(".") or path.name == "summary.json":
                continue
            artifact = campaign.LIBFUZZER_ARTIFACT.fullmatch(path.name)
            if artifact:
                try:
                    data = path.read_bytes()
                except OSError:
                    continue
                if hashlib.sha1(data).hexdigest() != artifact.group(2):
                    continue
                if _link_or_copy(path, dst_findings / path.name):
                    findings_added += 1
            elif FINDING_FILE.fullmatch(path.name):
                if path.name.endswith(".diagnostic") and not path.with_suffix(".input").is_file():
                    continue
                try:
                    data = path.read_bytes()
                except OSError:
                    continue
                if path.name.endswith(".input") and hashlib.sha256(data).hexdigest() != path.stem:
                    continue
                if _link_or_copy(path, dst_findings / path.name):
                    findings_added += 1
            elif path.name == "libfuzzer.log":
                if _link_or_copy(path, dst_findings / path.name):
                    findings_added += 1

    return corpus_added, findings_added


def _write_export_summary(db, state_dir: Path, export_dir: Path, *, host_tag: str, revision: str, workers: int, slots):
    if export_dir is None:
        return
    turns_done = db.execute("SELECT COUNT(*) FROM attempts WHERE state='done'").fetchone()[0]
    turns_paused = db.execute("SELECT COUNT(*) FROM attempts WHERE state='paused'").fetchone()[0]
    held = [
        r[0]
        for r in db.execute(
            "SELECT DISTINCT target FROM attempts WHERE state='failed' AND revision=? ORDER BY target",
            (revision,),
        )
    ]
    mutations = 0
    differences = 0
    for (raw_stats,) in db.execute("SELECT stats FROM attempts"):
        st = json.loads(raw_stats or "{}")
        differences += st.get("differences", 0)
        if "initial_callbacks" in st:
            mutations += max(0, st.get("callbacks", 0) - st["initial_callbacks"])
    corpus_inputs = sum(
        1 for p in state_dir.glob("*/corpus/*") if p.is_file() and not p.name.startswith(".")
    )
    artifacts = sum(
        1
        for p in state_dir.glob("*/findings/*/*")
        if p.is_file() and campaign.LIBFUZZER_ARTIFACT.fullmatch(p.name)
    )
    payload = {
        "host_tag": host_tag,
        "revision": revision,
        "workers": workers,
        "turns_done": turns_done,
        "turns_paused": turns_paused,
        "mutations": mutations,
        "differences": differences,
        "corpus_inputs": corpus_inputs,
        "artifact_findings": artifacts,
        "held": held,
        "active_targets": [s.target for s in sorted(slots.values(), key=lambda x: x.slot)],
        "updated_at": int(time.time()),
    }
    campaign.atomic(export_dir / "summary.json", json.dumps(payload, indent=2).encode("utf-8"))


def _import_incoming_corpora(import_dir: Path, state_dir: Path, active_targets, seen_imports):
    """Ingest corpus/seed files pushed via `idle push` into `<work>/in/<target>/{corpus,seeds}/`."""
    if import_dir is None or not import_dir.is_dir():
        return 0
    allowed = set(active_targets)
    added = 0
    for target_dir in sorted(import_dir.iterdir()):
        if not target_dir.is_dir() or target_dir.name not in allowed:
            continue
        target = target_dir.name
        dst_corpus = state_dir / target / "corpus"
        for sub in ("corpus", "seeds"):
            src_sub = target_dir / sub
            if not src_sub.is_dir():
                continue
            for path in src_sub.iterdir():
                if not path.is_file() or path.name.startswith("."):
                    continue
                try:
                    st = path.stat()
                except OSError:
                    continue
                key = (target, sub, path.name, st.st_mtime_ns, st.st_size)
                if key in seen_imports:
                    continue
                try:
                    data = path.read_bytes()
                except OSError:
                    continue
                sha1 = hashlib.sha1(data).hexdigest()
                if sub == "corpus" and CORPUS_FILE.fullmatch(path.name) and sha1 != path.name:
                    continue
                dest = dst_corpus / sha1
                if not dest.exists():
                    campaign.atomic(dest, data)
                    added += 1
                seen_imports.add(key)
    return added


def _ensure_state_initialized(
    db,
    state_dir,
    *,
    requested_targets,
    turn_seconds,
    seed,
    max_len,
    revision,
    loader,
    diversify_host=False,
    suite="all",
):
    db.execute("CREATE TABLE IF NOT EXISTS settings (id INTEGER PRIMARY KEY, config TEXT NOT NULL)")
    db.execute(
        "CREATE TABLE IF NOT EXISTS reader_checks (target TEXT, digest TEXT, PRIMARY KEY(target,digest))"
    )
    db.execute("""CREATE TABLE IF NOT EXISTS attempts
        (id INTEGER PRIMARY KEY, turn INTEGER, target TEXT, tier INTEGER, state TEXT,
         seconds INTEGER DEFAULT 0, stats TEXT DEFAULT '{}', updated INTEGER, revision TEXT, detail TEXT)""")
    db.execute("CREATE INDEX IF NOT EXISTS attempts_turn ON attempts(turn)")
    db.execute("CREATE INDEX IF NOT EXISTS attempts_target_state ON attempts(target,state)")
    db.execute("CREATE TABLE IF NOT EXISTS metadata (key TEXT PRIMARY KEY, value TEXT NOT NULL)")

    if requested_targets:
        bad_readers = [t for t in requested_targets if t in campaign.READERS]
        if bad_readers:
            raise ValueError(
                "Reader targets use cargo/GPU suites and are excluded from background CPU fuzzing: "
                + ", ".join(bad_readers)
            )
        if len(requested_targets) != len(set(requested_targets)):
            raise ValueError("Duplicate targets specified.")

    row = db.execute("SELECT config FROM settings WHERE id=1").fetchone()
    stamp = seed_sources_stamp(revision)
    if row is None:
        seeds_map = _all_seeds_with_trees(loader)
        if requested_targets:
            unknown = sorted(set(requested_targets) - set(seeds_map))
            if unknown:
                raise ValueError("Unknown target(s): " + ", ".join(unknown))
            targets = list(requested_targets)
        else:
            targets = _default_cpu_targets(seeds_map, suite=suite)
        if diversify_host and len(targets) > 1:
            h = _host_hash()
            offset = h % len(targets)
            targets = targets[offset:] + targets[:offset]
            seed = 1 + (seed + (h % 1_000_000)) % 2_147_483_646
        cfg = dict(
            version=1,
            targets=targets,
            all_targets=requested_targets is None,
            seconds=turn_seconds,
            seed=seed,
            max_len=max_len,
            farm=False,
            arch="arm64",
        )
        for target in targets:
            _materialize_target(state_dir, target, seeds_map[target])
        with db:
            db.execute("INSERT INTO settings VALUES (1, ?)", (json.dumps(cfg),))
            db.execute("INSERT OR REPLACE INTO metadata VALUES ('seed_sync_stamp', ?)", (stamp,))
        return cfg, targets

    cfg = json.loads(row[0])
    # Determine active target list for this run (always excluding GPU/reader suites).
    saved_cpu = [t for t in cfg["targets"] if t not in campaign.READERS]
    meta_row = db.execute("SELECT value FROM metadata WHERE key='seed_sync_stamp'").fetchone()
    need_sync = meta_row is None or meta_row[0] != stamp
    missing_explicit = [t for t in (requested_targets or ()) if t not in set(cfg["targets"])]
    if need_sync or missing_explicit:
        seeds_map = _all_seeds_with_trees(loader)
        if missing_explicit:
            unknown = sorted(set(missing_explicit) - set(seeds_map))
            if unknown:
                raise ValueError("Unknown target(s): " + ", ".join(unknown))
            for target in missing_explicit:
                _materialize_target(state_dir, target, seeds_map[target])
            cfg["targets"] = [*cfg["targets"], *missing_explicit]
            with db:
                db.execute("UPDATE settings SET config=? WHERE id=1", (json.dumps(cfg),))
            saved_cpu = [t for t in cfg["targets"] if t not in campaign.READERS]
        if cfg.get("all_targets") and requested_targets is None:
            existing = set(cfg["targets"])
            new_cpu = [t for t in _default_cpu_targets(seeds_map, suite=suite) if t not in existing]
            if new_cpu:
                for target in new_cpu:
                    _materialize_target(state_dir, target, seeds_map[target])
                cfg["targets"] = [*cfg["targets"], *new_cpu]
                with db:
                    db.execute("UPDATE settings SET config=? WHERE id=1", (json.dumps(cfg),))
                saved_cpu = [t for t in cfg["targets"] if t not in campaign.READERS]
        if need_sync:
            campaign.sync_seeds(state_dir, saved_cpu, lambda _: seeds_map)
            with db:
                db.execute("INSERT OR REPLACE INTO metadata VALUES ('seed_sync_stamp', ?)", (stamp,))

    active_targets = list(requested_targets) if requested_targets else saved_cpu
    for target in active_targets:
        (state_dir / target / "corpus").mkdir(parents=True, exist_ok=True)
        (state_dir / target / "seeds").mkdir(parents=True, exist_ok=True)
    return cfg, active_targets


def _pick_next_assignment(db, active_targets, held, in_flight, turn_seconds):
    """Resume a paused/interrupted turn if one is available, else schedule a fresh turn."""
    blocked = set(held) | set(in_flight)
    eligible = [t for t in active_targets if t not in blocked]
    if not eligible:
        return None

    # Prefer resuming any unfinished (paused/interrupted) turns that are not finished yet,
    # oldest first, so frequent short farm slices still complete full turns smoothly.
    unfinished = db.execute(
        """SELECT a.turn, a.target
           FROM attempts a
           WHERE a.id IN (SELECT MAX(id) FROM attempts GROUP BY turn)
             AND a.state IN ('paused', 'interrupted')
           ORDER BY a.turn ASC"""
    ).fetchall()
    eligible_set = set(eligible)
    for turn, target in unfinished:
        if target not in eligible_set:
            continue
        used = db.execute(
            "SELECT COALESCE(SUM(seconds), 0) FROM attempts WHERE turn=?", (turn,)
        ).fetchone()[0]
        remaining = max(1, turn_seconds - used)
        return turn, target, remaining

    next_turn = db.execute("SELECT COALESCE(MAX(turn), -1) + 1 FROM attempts").fetchone()[0]
    sub_cfg = {"targets": eligible}
    target = campaign.choose_target(db, sub_cfg, held, next_turn, exclude=in_flight)
    return next_turn, target, turn_seconds


def _drain_slot_log(slot):
    for line in slot.log_in:
        slot.tail.append(line.rstrip()[:1024])
        match = re.search(r"cov:\s*(\d+)\s+ft:\s*(\d+)", line)
        if match:
            slot.coverage.update(edges=int(match[1]), features=int(match[2]))
        if match := re.search(r"stat::number_of_executed_units:\s*(\d+)", line):
            slot.coverage["executions"] = int(match[1])
        if not slot.inited and re.match(r"#\d+\s+INITED\b", line):
            slot.inited = True
            slot.coverage["initial_callbacks"] = int(line[1:].split()[0])


def _read_slot_summary(slot):
    summary = slot.findings_dir / "summary.json"
    if summary.is_file():
        with contextlib.suppress(OSError, ValueError):
            slot.stats = json.loads(summary.read_bytes())
    combined = {**slot.coverage, **slot.stats}
    if "executions" in combined:
        combined["callbacks"] = max(combined.get("callbacks", 0), combined["executions"])
    return combined


def _cleanup_findings_dir(slot, *, keep_log):
    has_findings = False
    if slot.findings_dir.is_dir():
        for entry in list(slot.findings_dir.iterdir()):
            if entry.name.startswith("."):
                with contextlib.suppress(OSError):
                    entry.unlink()
            elif entry.name == "summary.json":
                continue
            elif entry.is_file():
                has_findings = True
        if keep_log or has_findings:
            if slot.log_path.is_file():
                with contextlib.suppress(OSError):
                    shutil.copyfile(slot.log_path, slot.findings_dir / "libfuzzer.log")
            return
        # No findings and no failure: drop the empty summary-only findings dir to keep disk tidy.
        with contextlib.suppress(OSError):
            (slot.findings_dir / "summary.json").unlink(missing_ok=True)
            slot.findings_dir.rmdir()


def _distill_target_corpus(binary, target_dir, target, tier, max_len, input_timeout, rss_limit_mb, attempt, stop_event):
    corpus_dir = target_dir / "corpus"
    if not corpus_dir.is_dir() or not any(p.is_file() and not p.name.startswith(".") for p in corpus_dir.iterdir()):
        return True
    merged = target_dir / f".merged.{attempt}"
    merged.mkdir(exist_ok=True)
    merge_opts = [
        "fuzz-parsers",
        "-merge=1",
        "-handle_term=1",
        "-handle_int=1",
        "-handle_usr1=1",
        f"-timeout={input_timeout}",
        f"-rss_limit_mb={rss_limit_mb}",
        f"-max_len={max_len}",
        str(merged),
        "corpus",
        "seeds",
    ]
    env = dict(
        os.environ,
        RERAIL_FUZZ_DIALECT=target,
        RERAIL_FUZZ_FINDINGS=str(target_dir / f".merge-findings.{attempt}"),
        RERAIL_LIBFUZZER_ARGS=json.dumps(merge_opts),
        RERAIL_FUZZ_TREE_TIER=str(tier),
        RERAIL_TEST_TIMEOUT="0",
    )
    (target_dir / f".merge-findings.{attempt}").mkdir(exist_ok=True)
    proc = subprocess.Popen(
        [str(binary), "--exact", TEST, "--ignored", "--nocapture"],
        env=env,
        cwd=target_dir,
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
    )
    try:
        while proc.poll() is None:
            if stop_event.is_set():
                with contextlib.suppress(ProcessLookupError):
                    proc.send_signal(signal.SIGUSR1)
                try:
                    proc.wait(timeout=0.5)
                except subprocess.TimeoutExpired:
                    with contextlib.suppress(ProcessLookupError):
                        proc.terminate()
                    try:
                        proc.wait(timeout=0.25)
                    except subprocess.TimeoutExpired:
                        with contextlib.suppress(ProcessLookupError):
                            proc.kill()
                        proc.wait()
                return False
            try:
                proc.wait(timeout=POLL_SECONDS)
            except subprocess.TimeoutExpired:
                pass
        if proc.returncode == 0 and any(p.is_file() for p in merged.iterdir()):
            kept = {p.name for p in merged.iterdir() if p.is_file() and CORPUS_FILE.fullmatch(p.name)}
            if kept:
                for old in list(corpus_dir.iterdir()):
                    if old.is_file() and not old.name.startswith(".") and old.name not in kept:
                        with contextlib.suppress(OSError):
                            old.unlink()
                for new in merged.iterdir():
                    if new.name in kept:
                        dest = corpus_dir / new.name
                        if not dest.exists():
                            campaign.atomic(dest, new.read_bytes())
        return True
    finally:
        if proc.poll() is None:
            with contextlib.suppress(ProcessLookupError):
                proc.kill()
            proc.wait()
        shutil.rmtree(merged, ignore_errors=True)
        shutil.rmtree(target_dir / f".merge-findings.{attempt}", ignore_errors=True)


def _spawn_slot(
    db,
    state_dir,
    binary,
    slot_idx,
    turn,
    target,
    budget_seconds,
    *,
    cfg,
    revision,
    input_timeout,
    rss_limit_mb,
    stop_event,
):
    tier = db.execute("SELECT COUNT(*) FROM attempts WHERE target=? AND state='done'", (target,)).fetchone()[0]
    with db:
        attempt = db.execute(
            "INSERT INTO attempts(turn,target,tier,state,updated,revision) VALUES(?,?,?,'running',?,?)",
            (turn, target, tier, int(time.time()), revision),
        ).lastrowid

    limit = cfg["max_len"]
    if target.startswith("tree-"):
        limit = 5
    elif target == "tape":
        limit = max(limit, 17000)
    elif (
        not target.startswith(("fragment-", "literal-", "reader-"))
        and tier > 0
        and tier % campaign.WIDE_INTERVAL == 0
    ):
        limit = max(limit, campaign.WIDE_MAX_LEN)

    target_dir = state_dir / target
    findings_dir = target_dir / "findings" / str(attempt)
    findings_dir.mkdir(parents=True, exist_ok=True)
    seed_val = 1 + (cfg["seed"] + attempt - 2) % 2147483646
    tree_tier = min(tier, 12)

    if tier > 0 and tier % campaign.MERGE_INTERVAL == 0:
        ok = _distill_target_corpus(
            binary, target_dir, target, tree_tier, limit, input_timeout, rss_limit_mb, attempt, stop_event
        )
        if not ok:
            with db:
                db.execute(
                    "UPDATE attempts SET state='paused', updated=? WHERE id=?",
                    (int(time.time()), attempt),
                )
            with contextlib.suppress(OSError):
                findings_dir.rmdir()
            return None

    options = [
        "fuzz-parsers",
        "-print_final_stats=1",
        "-shuffle=0",
        "-handle_term=1",
        "-handle_int=1",
        "-handle_usr1=1",
        f"-timeout={input_timeout}",
        f"-report_slow_units={0 if input_timeout == 0 else max(10, input_timeout * 2)}",
        f"-rss_limit_mb={rss_limit_mb}",
        f"-artifact_prefix={findings_dir.as_posix()}/",
        f"-seed={seed_val}",
        f"-max_len={limit}",
    ]
    if dict_text := build_dictionary(target):
        dict_path = target_dir / "dict.txt"
        data = dict_text.encode("utf-8")
        if not dict_path.is_file() or dict_path.read_bytes() != data:
            campaign.atomic(dict_path, data)
        options.append("-dict=dict.txt")
    options.extend(["corpus", "seeds"])

    env = dict(
        os.environ,
        RERAIL_FUZZ_DIALECT=target,
        RERAIL_FUZZ_FINDINGS=str(findings_dir),
        RERAIL_LIBFUZZER_ARGS=json.dumps(options),
        RERAIL_FUZZ_HEARTBEAT="1",
        RERAIL_FUZZ_TREE_TIER=str(tree_tier),
        RERAIL_TEST_TIMEOUT="0",
    )
    log_path = target_dir / f".slot-{slot_idx}.log"
    log_out = log_path.open("wb")
    log_in = log_path.open("r", errors="replace")
    try:
        # Keep children in the SAME process group as this runner so killpg(SIGTERM/SIGSTOP/SIGKILL)
        # from the build farm applies atomically to the whole tree with zero orphans.
        proc = subprocess.Popen(
            [str(binary), "--exact", TEST, "--ignored", "--nocapture"],
            env=env,
            cwd=target_dir,
            stdout=log_out,
            stderr=subprocess.STDOUT,
            stdin=subprocess.DEVNULL,
        )
    except Exception:
        log_in.close()
        log_out.close()
        with db:
            db.execute(
                "UPDATE attempts SET state='interrupted', updated=? WHERE id=?",
                (int(time.time()), attempt),
            )
        raise

    return WorkerSlot(
        slot=slot_idx,
        attempt=attempt,
        turn=turn,
        target=target,
        tier=tree_tier,
        budget_seconds=budget_seconds,
        findings_dir=findings_dir,
        log_path=log_path,
        proc=proc,
        log_out=log_out,
        log_in=log_in,
    )


def _write_runner_state(state_dir, *, pid, pgid, started_at, revision, binary, workers, slots):
    payload = {
        "pid": pid,
        "pgid": pgid,
        "started_at": started_at,
        "updated_at": int(time.time()),
        "revision": revision,
        "binary": str(binary),
        "workers": workers,
        "active": [
            {
                "slot": s.slot,
                "pid": s.proc.pid,
                "target": s.target,
                "turn": s.turn,
                "attempt": s.attempt,
                "seconds": int(s.active_elapsed),
            }
            for s in sorted(slots.values(), key=lambda x: x.slot)
        ],
    }
    campaign.atomic(state_dir / RUNNER_STATE, json.dumps(payload, indent=2).encode("utf-8"))


def _preempt_all_slots(slots, *, stop_grace):
    """Stop every live libFuzzer child simultaneously within a bounded deadline."""
    live = [s for s in slots.values() if s.proc.poll() is None]
    for s in live:
        with contextlib.suppress(ProcessLookupError):
            s.proc.send_signal(signal.SIGUSR1)

    deadline = time.monotonic() + max(0.05, stop_grace)
    while True:
        remaining = [s for s in live if s.proc.poll() is None]
        if not remaining or time.monotonic() >= deadline:
            break
        time.sleep(min(0.025, max(0.005, deadline - time.monotonic())))

    stragglers = [s for s in live if s.proc.poll() is None]
    if stragglers:
        for s in stragglers:
            with contextlib.suppress(ProcessLookupError):
                s.proc.terminate()
        term_deadline = time.monotonic() + TERM_GRACE_SECONDS
        while True:
            still = [s for s in stragglers if s.proc.poll() is None]
            if not still or time.monotonic() >= term_deadline:
                break
            time.sleep(0.02)
        for s in stragglers:
            if s.proc.poll() is None:
                with contextlib.suppress(ProcessLookupError):
                    s.proc.kill()
                s.proc.wait()


def _finalize_slot(db, slot, *, preempted, json_events):
    _drain_slot_log(slot)
    combined = _read_slot_summary(slot)
    slot.close_logs()
    rc = slot.proc.returncode
    elapsed_int = min(int(slot.active_elapsed), slot.budget_seconds)

    has_fatal_artifact = any(
        p.is_file()
        and (m := campaign.LIBFUZZER_ARTIFACT.fullmatch(p.name))
        and m.group(1) != "slow-unit"
        for p in (slot.findings_dir.iterdir() if slot.findings_dir.is_dir() else ())
    )
    if slot.fail_reason is not None:
        state = "failed"
        detail = json.dumps([*list(slot.tail), slot.fail_reason])
    elif preempted:
        # If the driver had already crashed or produced a crash/oom/timeout artifact before
        # preemption, record it as failed; otherwise preserve progress as paused.
        # Note: LLVM libFuzzer exits with 72 (InterruptExitCode) on SIGTERM/SIGINT, and 0 on SIGUSR1.
        clean_preempt_codes = {
            None,
            0,
            72,
            -signal.SIGUSR1,
            -signal.SIGTERM,
            -signal.SIGINT,
            -signal.SIGHUP,
            -signal.SIGKILL,
            129,
            130,
            143,
        }
        if has_fatal_artifact or (rc not in clean_preempt_codes):
            state = "failed"
            detail = json.dumps(list(slot.tail))
        else:
            state = "paused"
            detail = None
    else:
        ok = (
            rc == 0
            and slot.stopping
            and slot.active_elapsed >= slot.budget_seconds
            and combined.get("callbacks", 0) > 0
            and "edges" in slot.coverage
            and not has_fatal_artifact
        )
        state = "done" if ok else "failed"
        detail = None if ok else json.dumps(list(slot.tail))

    with db:
        db.execute(
            "UPDATE attempts SET state=?, seconds=?, stats=?, updated=?, detail=COALESCE(?, detail) WHERE id=?",
            (state, elapsed_int, json.dumps(combined), int(time.time()), detail, slot.attempt),
        )
    _cleanup_findings_dir(slot, keep_log=(state == "failed"))
    _emit(
        json_events,
        "turn_finished",
        slot=slot.slot,
        attempt=slot.attempt,
        turn=slot.turn,
        target=slot.target,
        state=state,
        seconds=elapsed_int,
        edges=combined.get("edges", 0),
        callbacks=combined.get("callbacks", 0),
        differences=combined.get("differences", 0),
    )
    return state


def cmd_build(args):
    stop_event = StopSignal()
    for sig in (signal.SIGTERM, signal.SIGINT, signal.SIGHUP):
        signal.signal(sig, lambda signum, _frame: stop_event.set(f"signal:{signum}"))
    try:
        binary, meta = build_cached(
            cache_dir=args.cache_dir,
            literals=not args.no_literals,
            force=args.force,
            stop_event=stop_event,
        )
    finally:
        stop_event.close()
    if binary is None:
        return EXIT_OK
    if args.json:
        print(json.dumps(meta, indent=2))
    else:
        status = "cached" if meta.get("cached") else "built"
        print(f"Fuzzer binary {status}: {binary} (rev={meta['revision'][:12]})")
    return EXIT_OK


def _resolve_binary(args, *, literals, stop_event):
    if args.binary:
        path = Path(args.binary).expanduser().resolve()
        if not path.is_file() or not os.access(path, os.X_OK):
            raise FileNotFoundError(f"Fuzzer binary not found or not executable: {path}")
        return path, {"binary": str(path), "revision": checkout_revision(), "cached": True, "stale": False}
    hit = load_cached_binary(cache_dir=args.cache_dir, allow_stale=args.allow_stale, literals=literals)
    if hit is not None:
        return hit
    if args.no_build:
        return None, None
    return build_cached(
        cache_dir=args.cache_dir,
        literals=literals,
        allow_stale=args.allow_stale,
        stop_event=stop_event,
    )


def run_background(args, *, loader=load_seeds, stop_event=None):
    state_dir = Path(args.state).expanduser().resolve()
    state_dir.mkdir(parents=True, exist_ok=True)

    owned_stop = stop_event is None
    stop_event = stop_event or StopSignal()
    reason_box = {}
    _apply_low_priority(args.nice)

    def _on_signal(signum, _frame):
        reason_box.setdefault("reason", f"signal:{signum}")
        stop_event.set()

    prev_handlers = {}
    if threading.current_thread() is threading.main_thread():
        for sig in (signal.SIGTERM, signal.SIGINT, signal.SIGHUP):
            prev_handlers[sig] = signal.getsignal(sig)
            signal.signal(sig, _on_signal)

    if args.stop_on_eof or os.environ.get("RERAIL_FUZZ_STOP_ON_EOF") == "1":
        threading.Thread(target=_watch_stdin_eof, args=(stop_event, reason_box), daemon=True).start()

    export_dir = Path(args.export_dir).expanduser().resolve() if getattr(args, "export_dir", None) else None
    export_corpus = bool(getattr(args, "export_corpus", False))
    import_dir = Path(args.import_dir).expanduser().resolve() if getattr(args, "import_dir", None) else None
    shutdown_file = (
        Path(args.shutdown_file).expanduser().resolve() if getattr(args, "shutdown_file", None) else None
    )
    diversify_host = bool(getattr(args, "diversify_host", False))
    host_tag = _host_tag()
    exported_corpus = {}
    seen_imports = set()
    if export_dir is not None:
        export_dir.mkdir(parents=True, exist_ok=True)
        if not export_corpus:
            _prune_exported_corpora(export_dir)

    dir_fd = os.open(state_dir, os.O_RDONLY)
    try:
        try:
            fcntl.flock(dir_fd, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except BlockingIOError:
            print(f"Another fuzzer instance already holds {state_dir}", file=sys.stderr)
            return EXIT_LOCK_BUSY

        # Clear any stale stop/pause marker left behind by an earlier stopped session.
        (state_dir / STOP_REQUEST).unlink(missing_ok=True)
        (state_dir / PAUSE_REQUEST).unlink(missing_ok=True)

        literals = True if not args.target else any(t.startswith("literal-") for t in args.target)
        binary, meta = _resolve_binary(args, literals=literals, stop_event=stop_event)
        if stop_event.is_set() and binary is None:
            return EXIT_OK
        if binary is None:
            print(
                "No cached fuzzer binary is ready. Run `scripts/dev/fuzz-background build` first "
                "(or omit --no-build / pass --allow-stale).",
                file=sys.stderr,
            )
            return EXIT_NOT_BUILT

        revision = checkout_revision()
        started_wall = int(time.time())
        active_run_seconds = 0.0
        last_run_tick = time.monotonic()
        turns_completed = 0
        turns_paused = 0
        slots = {}

        with contextlib.closing(campaign.open_db(state_dir / campaign.DB)) as db:
            cfg, active_targets = _ensure_state_initialized(
                db,
                state_dir,
                requested_targets=args.target,
                turn_seconds=args.turn_seconds,
                seed=args.seed,
                max_len=args.max_len,
                revision=revision,
                loader=loader,
                diversify_host=diversify_host,
                suite=getattr(args, "suite", "all"),
            )
            with db:
                db.execute("UPDATE attempts SET state='interrupted' WHERE state='running'")
            _import_incoming_corpora(import_dir, state_dir, active_targets, seen_imports)

            worker_count = max(1, min(args.workers, len(active_targets)))
            pid = os.getpid()
            pgid = os.getpgrp()
            _write_runner_state(
                state_dir,
                pid=pid,
                pgid=pgid,
                started_at=started_wall,
                revision=revision,
                binary=binary,
                workers=worker_count,
                slots=slots,
            )
            _emit(
                args.json_events,
                "started",
                pid=pid,
                pgid=pgid,
                workers=worker_count,
                revision=revision,
                binary=str(binary),
                targets=len(active_targets),
                cached_binary=bool(meta.get("cached", True)),
                stale_binary=bool(meta.get("stale", False)),
            )

            stop_file = state_dir / STOP_REQUEST
            pause_file = state_dir / PAUSE_REQUEST
            last_state_write = time.monotonic()
            last_import_scan = last_state_write

            try:
                while not stop_event.is_set():
                    if stop_file.exists():
                        reason_box.setdefault("reason", "stop_request")
                        stop_event.set()
                        break
                    if pause_file.exists():
                        reason_box.setdefault("reason", "pause_request")
                        stop_event.set()
                        break
                    if shutdown_file is not None and shutdown_file.exists():
                        reason_box.setdefault("reason", "shutdown")
                        stop_event.set()
                        break

                    now = time.monotonic()
                    if import_dir is not None and now - last_import_scan >= 30.0:
                        _import_incoming_corpora(import_dir, state_dir, active_targets, seen_imports)
                        last_import_scan = now
                    run_dt = min(max(0.0, now - last_run_tick), MAX_TICK_SECONDS)
                    last_run_tick = now
                    active_run_seconds += run_dt
                    if args.max_seconds is not None and active_run_seconds >= args.max_seconds:
                        reason_box.setdefault("reason", "max_seconds")
                        stop_event.set()
                        break

                    # Fill any free worker slots up to worker_count.
                    if len(slots) < worker_count:
                        held = {
                            r[0]
                            for r in db.execute(
                                "SELECT DISTINCT target FROM attempts WHERE state='failed' AND revision=?",
                                (revision,),
                            )
                        }
                        for slot_idx in range(worker_count):
                            if slot_idx in slots or stop_event.is_set():
                                continue
                            in_flight = {s.target for s in slots.values()}
                            assignment = _pick_next_assignment(
                                db, active_targets, held, in_flight, args.turn_seconds
                            )
                            if assignment is None:
                                break
                            turn, target, budget = assignment
                            if args.max_seconds is not None:
                                rem_wall = max(1, int(args.max_seconds - active_run_seconds))
                                budget = min(budget, rem_wall)
                            slot = _spawn_slot(
                                db,
                                state_dir,
                                binary,
                                slot_idx,
                                turn,
                                target,
                                budget,
                                cfg=cfg,
                                revision=revision,
                                input_timeout=args.input_timeout,
                                rss_limit_mb=args.rss_limit_mb,
                                stop_event=stop_event,
                            )
                            if slot is None:
                                turns_paused += 1
                                break
                            slots[slot_idx] = slot
                            _emit(
                                args.json_events,
                                "turn_started",
                                slot=slot.slot,
                                attempt=slot.attempt,
                                turn=slot.turn,
                                target=slot.target,
                                tier=slot.tier,
                                seconds=slot.budget_seconds,
                                pid=slot.proc.pid,
                            )
                        _write_runner_state(
                            state_dir,
                            pid=pid,
                            pgid=pgid,
                            started_at=started_wall,
                            revision=revision,
                            binary=binary,
                            workers=worker_count,
                            slots=slots,
                        )
                        last_state_write = time.monotonic()

                    if not slots:
                        reason_box.setdefault("reason", "all_targets_held")
                        break

                    # Poll active workers and advance active-only timers (SIGSTOP/SIGCONT safe).
                    finished_ids = []
                    for slot_idx, slot in list(slots.items()):
                        if stop_event.is_set():
                            break
                        tick_now = time.monotonic()
                        dt = min(max(0.0, tick_now - slot.last_tick), MAX_TICK_SECONDS)
                        slot.last_tick = tick_now
                        _drain_slot_log(slot)
                        if slot.inited:
                            slot.active_elapsed += dt
                        if slot.stopping:
                            slot.stopping_elapsed += dt

                        exited = slot.proc.poll() is not None
                        if exited:
                            if stop_event.is_set():
                                break
                            finished_ids.append(slot_idx)
                            continue

                        if tick_now - slot.last_checkpoint >= CHECKPOINT_SECONDS:
                            combined = _read_slot_summary(slot)
                            with db:
                                db.execute(
                                    "UPDATE attempts SET seconds=?, stats=?, updated=? WHERE id=?",
                                    (
                                        min(int(slot.active_elapsed), slot.budget_seconds),
                                        json.dumps(combined),
                                        int(time.time()),
                                        slot.attempt,
                                    ),
                                )
                            slot.last_checkpoint = tick_now
                            _export_target_outputs(state_dir, export_dir, host_tag, slot, exported_corpus, export_corpus=export_corpus)
                            callbacks = combined.get("callbacks", 0)
                            if callbacks > slot.last_callbacks:
                                slot.last_callbacks = callbacks
                                slot.active_idle = 0.0
                            else:
                                slot.active_idle += CHECKPOINT_SECONDS
                        elif slot.last_callbacks == 0:
                            slot.active_idle += dt

                        if slot.active_idle >= IDLE_SECONDS:
                            slot.fail_reason = f"The fuzz callback count did not advance for {int(IDLE_SECONDS)} seconds."
                            with contextlib.suppress(ProcessLookupError):
                                slot.proc.terminate()
                            finished_ids.append(slot_idx)
                            continue

                        if not slot.stopping and slot.active_elapsed >= slot.budget_seconds:
                            with contextlib.suppress(ProcessLookupError):
                                slot.proc.send_signal(signal.SIGUSR1)
                            slot.stopping = True
                            slot.stopping_elapsed = 0.0
                        elif slot.stopping and slot.stopping_elapsed >= max(10.0, args.stop_grace * 4):
                            with contextlib.suppress(ProcessLookupError):
                                slot.proc.terminate()

                    for slot_idx in finished_ids:
                        slot = slots.pop(slot_idx)
                        if slot.proc.poll() is None:
                            try:
                                slot.proc.wait(timeout=0.5)
                            except subprocess.TimeoutExpired:
                                with contextlib.suppress(ProcessLookupError):
                                    slot.proc.kill()
                                slot.proc.wait()
                        state = _finalize_slot(
                            db,
                            slot,
                            preempted=stop_event.is_set(),
                            json_events=args.json_events,
                        )
                        _export_target_outputs(state_dir, export_dir, host_tag, slot, exported_corpus, export_corpus=export_corpus)
                        if state == "done":
                            turns_completed += 1
                        elif state == "paused":
                            turns_paused += 1

                    if finished_ids or (time.monotonic() - last_state_write >= CHECKPOINT_SECONDS):
                        _write_runner_state(
                            state_dir,
                            pid=pid,
                            pgid=pgid,
                            started_at=started_wall,
                            revision=revision,
                            binary=binary,
                            workers=worker_count,
                            slots=slots,
                        )
                        if finished_ids:
                            _write_export_summary(
                                db,
                                state_dir,
                                export_dir,
                                host_tag=host_tag,
                                revision=revision,
                                workers=worker_count,
                                slots=slots,
                            )
                        last_state_write = time.monotonic()

                    if not finished_ids and not stop_event.is_set():
                        stop_event.wait(POLL_SECONDS)
            finally:
                stop_started = time.monotonic()
                reason = reason_box.get("reason", "stopped")
                if slots:
                    _emit(args.json_events, "stopping", reason=reason, active=len(slots))
                    _preempt_all_slots(slots, stop_grace=args.stop_grace)
                    for slot_idx in sorted(list(slots)):
                        slot = slots.pop(slot_idx)
                        state = _finalize_slot(db, slot, preempted=True, json_events=args.json_events)
                        _export_target_outputs(state_dir, export_dir, host_tag, slot, exported_corpus, export_corpus=export_corpus)
                        if state == "paused":
                            turns_paused += 1
                _write_export_summary(
                    db,
                    state_dir,
                    export_dir,
                    host_tag=host_tag,
                    revision=revision,
                    workers=worker_count,
                    slots=slots,
                )
                (state_dir / RUNNER_STATE).unlink(missing_ok=True)
                (state_dir / STOP_REQUEST).unlink(missing_ok=True)
                stop_ms = int((time.monotonic() - stop_started) * 1000)
                _emit(
                    args.json_events,
                    "stopped",
                    reason=reason,
                    stop_ms=stop_ms,
                    turns_completed=turns_completed,
                    turns_paused=turns_paused,
                )
        return EXIT_OK
    finally:
        for sig, handler in prev_handlers.items():
            signal.signal(sig, handler)
        if owned_stop:
            stop_event.close()
        with contextlib.suppress(OSError):
            fcntl.flock(dir_fd, fcntl.LOCK_UN)
        os.close(dir_fd)


def cmd_stop(args):
    state_dir = Path(args.state).expanduser().resolve()
    t0 = time.monotonic()
    runner_file = state_dir / RUNNER_STATE
    locked = _is_state_locked(state_dir)
    info = None
    if runner_file.is_file():
        with contextlib.suppress(OSError, ValueError):
            info = json.loads(runner_file.read_bytes())

    pid = info.get("pid") if isinstance(info, dict) else None
    pgid = info.get("pgid") if isinstance(info, dict) else None
    if not locked:
        runner_file.unlink(missing_ok=True)
        (state_dir / STOP_REQUEST).unlink(missing_ok=True)
        result = {"stopped": True, "was_running": False, "stop_ms": int((time.monotonic() - t0) * 1000)}
        if args.json:
            print(json.dumps(result))
        else:
            print("Background fuzzer is not running.")
        return EXIT_OK

    if state_dir.is_dir():
        (state_dir / STOP_REQUEST).touch()
    if _pid_alive(pid):
        with contextlib.suppress(ProcessLookupError, PermissionError):
            os.kill(pid, signal.SIGTERM)

    # Note: the OS releases the state-directory flock immediately on process exit
    # (even if the parent supervisor has not yet reaped the zombie with waitpid).
    deadline = time.monotonic() + max(0.2, args.timeout)
    while time.monotonic() < deadline:
        if not _is_state_locked(state_dir):
            break
        time.sleep(0.025)

    escalated = False
    if _is_state_locked(state_dir):
        escalated = True
        if isinstance(pgid, int) and pgid > 0 and pgid != os.getpgrp():
            with contextlib.suppress(ProcessLookupError, PermissionError):
                os.killpg(pgid, signal.SIGKILL)
        elif _pid_alive(pid):
            with contextlib.suppress(ProcessLookupError, PermissionError):
                os.kill(pid, signal.SIGKILL)
        kill_deadline = time.monotonic() + 1.0
        while time.monotonic() < kill_deadline and _is_state_locked(state_dir):
            time.sleep(0.025)
        runner_file.unlink(missing_ok=True)
        (state_dir / STOP_REQUEST).unlink(missing_ok=True)

    stopped = not _is_state_locked(state_dir)
    if stopped:
        runner_file.unlink(missing_ok=True)
        (state_dir / STOP_REQUEST).unlink(missing_ok=True)
    result = {
        "stopped": stopped,
        "was_running": True,
        "escalated": escalated,
        "stop_ms": int((time.monotonic() - t0) * 1000),
    }
    if args.json:
        print(json.dumps(result))
    else:
        print(f"Stopped background fuzzer in {result['stop_ms']}ms" + (" (escalated)" if escalated else ""))
    return EXIT_OK if result["stopped"] else 1


def cmd_status(args):
    state_dir = Path(args.state).expanduser().resolve()
    locked = _is_state_locked(state_dir)
    runner = None
    runner_file = state_dir / RUNNER_STATE
    if runner_file.is_file():
        with contextlib.suppress(OSError, ValueError):
            runner = json.loads(runner_file.read_bytes())
    if runner and not locked:
        runner = None

    exact_bin = load_cached_binary(cache_dir=args.cache_dir, allow_stale=False, literals=True)
    stale_bin = exact_bin or load_cached_binary(cache_dir=args.cache_dir, allow_stale=True, literals=True)

    db_path = state_dir / campaign.DB
    initialized = db_path.is_file()
    summary = {
        "state": str(state_dir),
        "initialized": initialized,
        "running": locked,
        "runner": runner,
        "binary_ready": exact_bin is not None,
        "binary_available_stale": stale_bin is not None,
        "binary": str(stale_bin[0]) if stale_bin else None,
        "binary_revision": stale_bin[1].get("revision") if stale_bin else None,
        "checkout_revision": checkout_revision(),
    }
    if initialized:
        revision = summary["checkout_revision"]
        with contextlib.closing(sqlite3.connect(db_path.resolve().as_uri() + "?mode=ro", uri=True, timeout=5.0)) as db:
            db.execute("PRAGMA busy_timeout=5000")
            turns_done = db.execute("SELECT COUNT(*) FROM attempts WHERE state='done'").fetchone()[0]
            turns_paused = db.execute("SELECT COUNT(*) FROM attempts WHERE state='paused'").fetchone()[0]
            held = [
                r[0]
                for r in db.execute(
                    "SELECT DISTINCT target FROM attempts WHERE state='failed' AND revision=? ORDER BY target",
                    (revision,),
                )
            ]
            mutations = 0
            differences = 0
            for (raw_stats,) in db.execute("SELECT stats FROM attempts"):
                st = json.loads(raw_stats or "{}")
                differences += st.get("differences", 0)
                if "initial_callbacks" in st:
                    mutations += max(0, st.get("callbacks", 0) - st["initial_callbacks"])
        corpus_inputs = sum(
            1 for p in state_dir.glob("*/corpus/*") if p.is_file() and not p.name.startswith(".")
        )
        artifacts = sum(
            1
            for p in state_dir.glob("*/findings/*/*")
            if p.is_file() and campaign.LIBFUZZER_ARTIFACT.fullmatch(p.name)
        )
        summary.update(
            turns_done=turns_done,
            turns_paused=turns_paused,
            held=held,
            mutations=mutations,
            differences=differences,
            corpus_inputs=corpus_inputs,
            artifact_findings=artifacts,
        )

    if args.json:
        print(json.dumps(summary, indent=2))
    else:
        state_str = "running" if summary["running"] else "stopped"
        bin_str = "ready" if summary["binary_ready"] else ("stale" if summary["binary_available_stale"] else "unbuilt")
        extra = ""
        if initialized:
            extra = (
                f", corpus={summary['corpus_inputs']}, turns_done={summary['turns_done']}, "
                f"mutations={summary['mutations']}, artifacts={summary['artifact_findings']}"
            )
        print(f"{state_str} (binary={bin_str}{extra})")
    return EXIT_OK


def _merge_one(src: Path, dst: Path):
    src_tag = hashlib.sha256(str(src).encode("utf-8")).hexdigest()[:8]
    corpus_added = 0
    findings_added = 0
    targets_touched = set()

    for target_dir in sorted(src.iterdir()):
        if not target_dir.is_dir() or target_dir.name.startswith("."):
            continue
        target = target_dir.name
        src_corpus = target_dir / "corpus"
        if src_corpus.is_dir():
            dst_corpus = dst / target / "corpus"
            for path in src_corpus.iterdir():
                if not path.is_file() or not CORPUS_FILE.fullmatch(path.name):
                    continue
                dest = dst_corpus / path.name
                if dest.exists():
                    continue
                data = path.read_bytes()
                if hashlib.sha1(data).hexdigest() != path.name:
                    continue
                campaign.atomic(dest, data)
                corpus_added += 1
                targets_touched.add(target)

        src_findings = target_dir / "findings"
        if src_findings.is_dir():
            for attempt_dir in sorted(src_findings.iterdir()):
                if not attempt_dir.is_dir() or attempt_dir.name.startswith("."):
                    continue
                dst_attempt = dst / target / "findings" / f"merged-{src_tag}-{attempt_dir.name}"
                for path in attempt_dir.iterdir():
                    if not path.is_file() or path.name.startswith("."):
                        continue
                    dest = dst_attempt / path.name
                    if dest.exists():
                        continue
                    artifact = campaign.LIBFUZZER_ARTIFACT.fullmatch(path.name)
                    if artifact:
                        data = path.read_bytes()
                        if hashlib.sha1(data).hexdigest() != artifact.group(2):
                            continue
                        campaign.atomic(dest, data)
                        findings_added += 1
                        targets_touched.add(target)
                    elif FINDING_FILE.fullmatch(path.name):
                        data = path.read_bytes()
                        if path.name.endswith(".input") and hashlib.sha256(data).hexdigest() != path.stem:
                            continue
                        campaign.atomic(dest, data)
                        findings_added += 1
                        targets_touched.add(target)
                    elif path.name == "libfuzzer.log":
                        campaign.atomic(dest, path.read_bytes())
                        findings_added += 1
                        targets_touched.add(target)

    return corpus_added, findings_added, targets_touched


def cmd_merge(args):
    src = Path(args.src).expanduser().resolve()
    dst = Path(args.dst).expanduser().resolve()
    if not src.is_dir():
        raise FileNotFoundError(f"Source state directory not found: {src}")
    dst.mkdir(parents=True, exist_ok=True)
    corpus_added, findings_added, targets_touched = _merge_one(src, dst)
    result = {
        "from": str(src),
        "to": str(dst),
        "corpus_added": corpus_added,
        "findings_added": findings_added,
        "targets_touched": len(targets_touched),
    }
    if args.json:
        print(json.dumps(result, indent=2))
    else:
        print(
            f"Merged {corpus_added} corpus inputs and {findings_added} finding files "
            f"across {len(targets_touched)} targets."
        )
    return EXIT_OK


def cmd_idle(args):
    work_raw = args.work or os.environ.get("RERAIL_FARM_IDLE_DIR")
    if not work_raw:
        raise ValueError("Set RERAIL_FARM_IDLE_DIR (done automatically by farm idle) or pass --work DIR.")
    work = Path(work_raw).expanduser().resolve()
    work.mkdir(parents=True, exist_ok=True)
    suite = getattr(args, "suite", "all")
    effective_targets = args.target
    if not effective_targets and suite == "mapped":
        effective_targets = list(campaign.MAPPED_TARGETS)
    run_args = argparse.Namespace(
        state=work / "state",
        cache_dir=work / "cache",
        export_dir=work / "out",
        export_corpus=args.export_corpus,
        import_dir=work / "in",
        shutdown_file=work / "shutdown",
        diversify_host=not args.no_diversify,
        workers=args.workers if args.workers is not None else _auto_workers(),
        turn_seconds=args.turn_seconds,
        max_seconds=args.max_seconds,
        stop_grace=args.stop_grace,
        target=effective_targets,
        suite=suite,
        binary=args.binary,
        no_build=args.no_build,
        allow_stale=args.allow_stale,
        stop_on_eof=False,
        nice=args.nice,
        input_timeout=args.input_timeout,
        rss_limit_mb=args.rss_limit_mb,
        seed=args.seed,
        max_len=args.max_len,
        json_events=args.json_events,
    )
    return run_background(run_args)


def cmd_collect(args):
    idle_dir = (
        Path(args.idle_dir).expanduser().resolve()
        if args.idle_dir
        else (DEFAULT_IDLE_RESULTS_ROOT / args.idle_name).resolve()
    )
    dst = Path(args.dst).expanduser().resolve()
    if not idle_dir.is_dir():
        raise FileNotFoundError(f"Idle results directory not found: {idle_dir}")
    dst.mkdir(parents=True, exist_ok=True)

    total_corpus = 0
    total_findings = 0
    targets_touched = set()
    hosts = []
    for host_dir in sorted(idle_dir.iterdir()):
        if not host_dir.is_dir() or host_dir.name.startswith("."):
            continue
        c_added, f_added, touched = _merge_one(host_dir, dst)
        total_corpus += c_added
        total_findings += f_added
        targets_touched |= touched
        host_summary = None
        summary_file = host_dir / "summary.json"
        if summary_file.is_file():
            with contextlib.suppress(OSError, ValueError):
                host_summary = json.loads(summary_file.read_bytes())
        hosts.append(
            {
                "host": host_dir.name,
                "corpus_added": c_added,
                "findings_added": f_added,
                "summary": host_summary,
            }
        )

    result = {
        "idle_dir": str(idle_dir),
        "to": str(dst),
        "hosts": hosts,
        "corpus_added": total_corpus,
        "findings_added": total_findings,
        "targets_touched": len(targets_touched),
    }
    if args.json:
        print(json.dumps(result, indent=2))
    else:
        print(
            f"Collected {total_corpus} corpus inputs and {total_findings} finding files "
            f"from {len(hosts)} host(s) across {len(targets_touched)} targets into {dst}."
        )
        for h in hosts:
            s = h["summary"] or {}
            if s:
                print(
                    f"  {h['host']}: rev={str(s.get('revision', '?'))[:10]}, workers={s.get('workers', '?')}, "
                    f"turns={s.get('turns_done', 0)}, mutations={s.get('mutations', 0)}, "
                    f"artifacts={s.get('artifact_findings', 0)}, +{h['corpus_added']} corpus, +{h['findings_added']} findings"
                )
            else:
                print(f"  {h['host']}: +{h['corpus_added']} corpus, +{h['findings_added']} findings")
    return EXIT_OK


def build_parser(*, prog="fuzz-background", default_suite="all", default_idle_name="parser-fuzz", default_max_len=2048):
    parser = argparse.ArgumentParser(
        prog=prog,
        description="Start/stop preemptible background fuzzers on a moment's notice.",
    )
    sub = parser.add_subparsers(dest="command", required=True)

    p_build = sub.add_parser("build", help="build and cache the instrumented fuzzer binary outside target/")
    p_build.add_argument("--cache-dir", type=Path, help="override binary cache directory")
    p_build.add_argument("--force", action="store_true", help="rebuild even if current revision is cached")
    p_build.add_argument(
        "--no-literals",
        action="store_true",
        default=(default_suite == "mapped"),
        help="omit literal-extractor crate instrumentation",
    )
    p_build.add_argument("--json", action="store_true", help="print build metadata as JSON")

    p_run = sub.add_parser("run", help="run preemptible background libFuzzer workers until signaled")
    p_run.add_argument("--state", type=Path, required=True, help="persistent campaign state directory")
    p_run.add_argument("--workers", type=int, default=1, help="concurrent libFuzzer worker count (default 1)")
    p_run.add_argument("--turn-seconds", type=int, default=300, help="active fuzz seconds per target turn (default 300)")
    p_run.add_argument("--max-seconds", type=float, help="optional maximum active run duration before clean exit")
    p_run.add_argument(
        "--stop-grace",
        type=float,
        default=DEFAULT_STOP_GRACE,
        help="seconds to wait for libFuzzer graceful SIGUSR1 exit before escalation (default 1.5)",
    )
    p_run.add_argument(
        "--suite",
        choices=["all", "parser", "mapped"],
        default=default_suite,
        help=f"target suite when --target is not passed (default {default_suite})",
    )
    p_run.add_argument("--target", action="append", help="restrict to specific CPU target(s) (repeatable)")
    p_run.add_argument("--binary", type=Path, help="explicit prebuilt instrumented fuzzer binary")
    p_run.add_argument("--cache-dir", type=Path, help="override binary cache directory")
    p_run.add_argument(
        "--no-build",
        action="store_true",
        help="never invoke cargo; exit 75 if no usable cached binary is ready",
    )
    p_run.add_argument(
        "--allow-stale",
        action="store_true",
        help="reuse a cached binary even if HEAD has moved since it was built",
    )
    p_run.add_argument(
        "--stop-on-eof",
        action="store_true",
        help="stop cleanly as soon as stdin reaches EOF (ideal for supervisor pipes)",
    )
    p_run.add_argument("--nice", type=int, default=19, help="process nice value (default 19)")
    p_run.add_argument("--input-timeout", type=int, default=INPUT_TIMEOUT_SECONDS, help="per-input timeout in seconds")
    p_run.add_argument("--rss-limit-mb", type=int, default=RSS_LIMIT_MB, help="per-worker RSS limit in MB")
    p_run.add_argument("--seed", type=int, default=19701, help="base libFuzzer PRNG seed")
    p_run.add_argument(
        "--max-len",
        type=int,
        default=default_max_len,
        help=f"default max input length in bytes (default {default_max_len})",
    )
    p_run.add_argument("--json-events", action="store_true", help="emit one-line JSON lifecycle events to stdout")

    p_stop = sub.add_parser("stop", help="idempotently stop a running background fuzzer instance")
    p_stop.add_argument("--state", type=Path, required=True, help="campaign state directory")
    p_stop.add_argument("--timeout", type=float, default=3.0, help="seconds to wait before SIGKILL escalation")
    p_stop.add_argument("--json", action="store_true", help="print result as JSON")

    p_status = sub.add_parser("status", help="fast, non-blocking status of background fuzzer and binary cache")
    p_status.add_argument("--state", type=Path, required=True, help="campaign state directory")
    p_status.add_argument("--cache-dir", type=Path, help="override binary cache directory")
    p_status.add_argument("--json", action="store_true", help="print status as JSON")

    p_merge = sub.add_parser("merge", help="merge corpus and verified findings from one state dir into another")
    p_merge.add_argument("--from", dest="src", type=Path, required=True, help="source state directory")
    p_merge.add_argument("--to", dest="dst", type=Path, required=True, help="destination state directory")
    p_merge.add_argument("--json", action="store_true", help="print merge counts as JSON")

    p_idle = sub.add_parser(
        "idle",
        help="run inside the build farm's idle-work supervisor (uses RERAIL_FARM_IDLE_DIR)",
    )
    p_idle.add_argument("--work", type=Path, help="override RERAIL_FARM_IDLE_DIR for local testing")
    p_idle.add_argument("--workers", type=int, help="override auto-sized worker count")
    p_idle.add_argument("--turn-seconds", type=int, default=300, help="active fuzz seconds per target turn (default 300)")
    p_idle.add_argument("--max-seconds", type=float, help="optional maximum active run duration")
    p_idle.add_argument("--stop-grace", type=float, default=DEFAULT_STOP_GRACE, help="SIGUSR1 grace seconds")
    p_idle.add_argument(
        "--suite",
        choices=["all", "parser", "mapped"],
        default=default_suite,
        help=f"target suite when --target is not passed (default {default_suite})",
    )
    p_idle.add_argument("--target", action="append", help="restrict to specific CPU target(s)")
    p_idle.add_argument("--binary", type=Path, help="explicit prebuilt instrumented fuzzer binary")
    p_idle.add_argument("--no-build", action="store_true", help="exit 75 if no cached binary is ready")
    p_idle.add_argument("--allow-stale", action="store_true", help="reuse cached binary across commits")
    p_idle.add_argument("--no-diversify", action="store_true", help="disable per-host seed/target-order offset")
    p_idle.add_argument("--nice", type=int, default=19, help="process nice value (default 19)")
    p_idle.add_argument(
        "--input-timeout",
        type=int,
        default=0,
        help="per-input libFuzzer wall-clock timeout (default 0: disabled so farm SIGSTOP/SIGCONT never causes false timeouts)",
    )
    p_idle.add_argument("--rss-limit-mb", type=int, default=IDLE_RSS_LIMIT_MB, help="per-worker RSS limit in MB (default 1024)")
    p_idle.add_argument("--seed", type=int, default=19701, help="base libFuzzer PRNG seed")
    p_idle.add_argument(
        "--max-len",
        type=int,
        default=default_max_len,
        help=f"default max input length in bytes (default {default_max_len})",
    )
    p_idle.add_argument(
        "--export-corpus",
        action="store_true",
        help="also hardlink raw per-target corpus files into work/out/ for `idle pull` (off by default to avoid syncing millions of tiny files)",
    )
    p_idle.add_argument("--json-events", action="store_true", help="emit one-line JSON lifecycle events to stdout")

    p_collect = sub.add_parser(
        "collect",
        help="merge pulled farm idle results (~/.local/state/rerail-farm/idle/NAME/*) into a campaign directory",
    )
    p_collect.add_argument(
        "--idle-name",
        default=default_idle_name,
        help=f"farm idle job name (default {default_idle_name})",
    )
    p_collect.add_argument("--idle-dir", type=Path, help="explicit directory containing per-host pulled outputs")
    p_collect.add_argument("--to", dest="dst", type=Path, required=True, help="destination campaign directory")
    p_collect.add_argument("--json", action="store_true", help="print collected summary as JSON")

    return parser


def main(argv=None, *, prog="fuzz-background", default_suite="all", default_idle_name="parser-fuzz", default_max_len=2048):
    parser = build_parser(
        prog=prog,
        default_suite=default_suite,
        default_idle_name=default_idle_name,
        default_max_len=default_max_len,
    )
    args = parser.parse_args(argv)
    if args.command == "build":
        return cmd_build(args)
    if args.command == "run":
        if args.workers < 1 or args.turn_seconds < 1 or args.seed < 1 or args.max_len < 1:
            parser.error("--workers, --turn-seconds, --seed, and --max-len must be positive")
        if args.max_seconds is not None and args.max_seconds <= 0:
            parser.error("--max-seconds must be positive")
        if args.stop_grace <= 0:
            parser.error("--stop-grace must be positive")
        if not args.target and args.suite == "mapped":
            args.target = list(campaign.MAPPED_TARGETS)
        return run_background(args)
    if args.command == "idle":
        if (args.workers is not None and args.workers < 1) or args.turn_seconds < 1 or args.seed < 1 or args.max_len < 1:
            parser.error("--workers, --turn-seconds, --seed, and --max-len must be positive")
        if args.max_seconds is not None and args.max_seconds <= 0:
            parser.error("--max-seconds must be positive")
        if args.stop_grace <= 0:
            parser.error("--stop-grace must be positive")
        return cmd_idle(args)
    if args.command == "stop":
        return cmd_stop(args)
    if args.command == "status":
        return cmd_status(args)
    if args.command == "merge":
        return cmd_merge(args)
    if args.command == "collect":
        return cmd_collect(args)
    parser.error(f"Unknown command: {args.command}")
    return 2
