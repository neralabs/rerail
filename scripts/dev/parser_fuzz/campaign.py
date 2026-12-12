"""Durable, time-sliced campaigns for the repository's parser and reader tests."""

import base64
import contextlib
import fcntl
import hashlib
import json
import os
from pathlib import Path
import re
import signal
import sqlite3
import subprocess
import sys
import tempfile
import time
import zipfile

from .build import ROOT
from .dictionaries import build_dictionary

PRIORITY = ["rr", "python", "json", "java", "rust"]
TREES = PRIORITY + [
    "c",
    "cpp",
    "csharp",
    "go",
    "javascript",
    "typescript",
    "tsx",
    "kotlin",
    "scala",
    "swift",
    "php",
    "sql",
]
AOT_TARGETS = ["aot-rr", "aot-python", "aot-json", "aot-kotlin", "aot-uglycl"]
MAPPED_TARGETS = ["mapped-tape-f17p", "mapped-tape-f17l", "mapped-tape-f17", "mapped-tape-f16", "mapped-tape-f16z", "mapped-aux-newlines", "mapped-blocks"]
READERS = {"reader-vector": "vector", "reader-metal": "device", "reader-cuda": "device"}
PREFIX = "RERAIL_FUZZ_EVENT "
DB = "campaign.sqlite3"
LIBFUZZER_ARTIFACT = re.compile(r"^(crash|oom|timeout|slow-unit)-([a-f0-9]{40})$")
MERGE_INTERVAL = 8
WIDE_INTERVAL = 4
WIDE_MAX_LEN = 131072


def open_db(path):
    db = sqlite3.connect(path, timeout=5.0)
    db.execute("PRAGMA journal_mode=WAL")
    db.execute("PRAGMA synchronous=NORMAL")
    db.execute("PRAGMA busy_timeout=5000")
    return db


def checkout_revision():
    if revision := os.environ.get("RERAIL_FUZZ_REVISION"):
        return revision
    result = subprocess.run(["git", "rev-parse", "HEAD"], cwd=ROOT, text=True, capture_output=True)
    return result.stdout.strip() if result.returncode == 0 else "unversioned"


def atomic(path, data):
    path.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.NamedTemporaryFile(dir=path.parent, prefix=".pending-", delete=False) as f:
        tmp = Path(f.name)
        try:
            f.write(data)
            f.flush()
            os.fsync(f.fileno())
            f.close()
            os.replace(tmp, path)
            fd = os.open(path.parent, os.O_RDONLY)
            try:
                os.fsync(fd)
            finally:
                os.close(fd)
        finally:
            tmp.unlink(missing_ok=True)


def initialize(db, out, args, load_seeds):
    db.execute("CREATE TABLE IF NOT EXISTS settings (id INTEGER PRIMARY KEY, config TEXT NOT NULL)")
    db.execute(
        "CREATE TABLE IF NOT EXISTS reader_checks (target TEXT, digest TEXT, PRIMARY KEY(target,digest))"
    )
    db.execute("""CREATE TABLE IF NOT EXISTS attempts
        (id INTEGER PRIMARY KEY, turn INTEGER, target TEXT, tier INTEGER, state TEXT,
         seconds INTEGER DEFAULT 0, stats TEXT DEFAULT '{}', updated INTEGER, revision TEXT, detail TEXT)""")
    db.execute("CREATE INDEX IF NOT EXISTS attempts_turn ON attempts(turn)")
    db.execute("CREATE INDEX IF NOT EXISTS attempts_target_state ON attempts(target,state)")
    pending = out / "initializing.json"
    row = db.execute("SELECT config FROM settings WHERE id=1").fetchone()
    if row:
        cfg = json.loads(row[0])
        pending.unlink(missing_ok=True)
        for requested, saved in [
            (args.dialect, cfg["targets"]),
            (args.turn_seconds, cfg["seconds"]),
            (args.seed, cfg["seed"]),
            (args.max_len, cfg["max_len"]),
        ]:
            if requested is not None and requested != saved:
                raise ValueError(
                    "These options differ from the saved campaign. Resume with --continuous --out DIR."
                )
        if args.import_corpus or args.additional_seeds:
            raise ValueError("Seed imports apply when the campaign starts.")
        # If this campaign tracks the full default target set, seamlessly adopt newly added
        # targets (such as newly registered `aot-*` Bitlex targets) on resume.
        if cfg.get("all_targets") or (args.dialect is None and len(cfg["targets"]) >= 50):
            sync_new_targets(db, out, cfg, load_seeds)
        return cfg
    if pending.exists():
        saved = json.loads(pending.read_bytes())
        cfg = saved["config"]
        args.dialect, args.turn_seconds, args.seed, args.max_len = (
            cfg["targets"],
            cfg["seconds"],
            cfg["seed"],
            cfg["max_len"],
        )
        args.farm, args.farm_arch = cfg["farm"], cfg["arch"]
        args.import_corpus = [Path(p) for p in saved["imports"]]
        args.additional_seeds = Path(saved["extra"]) if saved["extra"] else None
    seeds = load_seeds(args.additional_seeds)
    for label in TREES:
        # At least one useful starting recipe for each family, including byte-boundary values.
        recipes = [
            bytes([family, a, b, b, a])
            for family in range(4)
            for a, b in [(0, 0), (15, 0), (255, 1), (255, 255)]
        ]
        seeds["tree-" + label] = {
            hashlib.sha256(r).hexdigest(): ("expression tree recipe", r) for r in recipes
        }
    for reader in READERS:
        seeds[reader] = {}
    first = [
        "tree-rr",
        "python",
        "tree-json",
        "java",
        "tree-rust",
        "tape",
        *READERS,
        *AOT_TARGETS,
        *MAPPED_TARGETS,
        "rr",
        "tree-python",
        "json",
        "tree-java",
        "rust",
    ]
    targets = args.dialect or first + sorted(set(seeds) - set(first))
    if len(targets) != len(set(targets)) or set(targets) - set(seeds):
        raise ValueError("Select distinct targets from " + ", ".join(sorted(seeds)))
    cfg = dict(
        version=1,
        targets=targets,
        all_targets=args.dialect is None,
        seconds=args.turn_seconds or 600,
        seed=args.seed or 19701,
        max_len=args.max_len or 2048,
        farm=args.farm,
        arch=args.farm_arch,
    )
    seed_targets = list(dict.fromkeys([*targets, *(["tape"] if set(targets) & READERS.keys() else [])]))
    for src in args.import_corpus or ():
        if not any((src / t / "corpus").is_dir() for t in seed_targets):
            raise ValueError(f"No selected target has a corpus in {src}")
    atomic(
        pending,
        json.dumps(
            dict(
                config=cfg,
                imports=[str(p.resolve()) for p in args.import_corpus or ()],
                extra=str(args.additional_seeds.resolve()) if args.additional_seeds else None,
            )
        ).encode(),
    )
    for t in seed_targets:
        base = out / t
        (base / "corpus").mkdir(parents=True, exist_ok=True)
        manifest = []
        for digest, (origin, data) in sorted(seeds[t].items()):
            atomic(base / "seeds" / digest, data)
            manifest.append(dict(sha256=digest, origin=origin, bytes=len(data)))
        atomic(base / "seeds.json", json.dumps(manifest).encode())
        for src in args.import_corpus or ():
            for path in (src / t / "corpus").glob("*"):
                if path.is_file() and not path.name.startswith("."):
                    data = path.read_bytes()
                    dest = base / "corpus" / hashlib.sha1(data).hexdigest()
                    if not dest.exists():
                        atomic(dest, data)
    with db:
        db.execute("INSERT INTO settings VALUES (1, ?)", (json.dumps(cfg),))
    pending.unlink()
    return cfg


def status(out):
    revision = checkout_revision()
    with contextlib.closing(sqlite3.connect((out / DB).resolve().as_uri() + "?mode=ro", uri=True, timeout=5.0)) as db:
        db.execute("PRAGMA busy_timeout=5000")
        db.execute("BEGIN")
        row = db.execute("SELECT config FROM settings WHERE id=1").fetchone()
        if row is None:
            print(json.dumps(dict(state="initializing")))
            return
        cfg = json.loads(row[0])
        held = [
            r[0]
            for r in db.execute(
                "SELECT DISTINCT target FROM attempts WHERE state='failed' AND revision=? ORDER BY target",
                (revision,),
            )
        ]
        rows = db.execute(
            "SELECT id,turn,target,tier,state,seconds,stats,updated,detail FROM attempts ORDER BY id"
        ).fetchall()
        readers = dict(db.execute("SELECT target, COUNT(*) FROM reader_checks GROUP BY target"))
    counts = {}
    for _, _, target, _, state, _, stats, _, _ in rows:
        stats = json.loads(stats)
        item = counts.setdefault(
            target, dict(turns=0, callbacks=0, mutations=0, differences=0, max_depth=0, max_fanout=0)
        )
        item["turns"] += state == "done"
        for key in ("callbacks", "differences"):
            item[key] += stats.get(key, 0)
        if "initial_callbacks" in stats:
            item["mutations"] += max(0, stats.get("callbacks", 0) - stats["initial_callbacks"])
        for key in ("max_depth", "max_fanout"):
            item[key] = max(item[key], stats.get(key, 0))
    last = None
    if rows:
        i, turn, target, tier, state, seconds, stats, updated, detail = rows[-1]
        last = dict(
            attempt=i,
            turn=turn,
            target=target,
            tier=tier,
            state=state,
            seconds=seconds,
            stats=json.loads(stats),
            updated=updated,
            detail=detail,
        )
    fd = os.open(out, os.O_RDONLY)
    try:
        try:
            fcntl.flock(fd, fcntl.LOCK_SH | fcntl.LOCK_NB)
            active = False
        except BlockingIOError:
            active = True
    finally:
        os.close(fd)
    if last and last["state"] == "running" and not active:
        last["state"] = "interrupted"
    corpus_inputs = sum(1 for p in out.glob("*/corpus/*") if not p.name.startswith(".") and p.is_file())
    artifacts = sum(
        1
        for p in out.glob("*/findings/*/*")
        if p.is_file() and LIBFUZZER_ARTIFACT.fullmatch(p.name)
    )
    print(
        json.dumps(
            dict(
                active=active,
                target_count=len(cfg["targets"]),
                turn_seconds=cfg["seconds"],
                corpus_inputs=corpus_inputs,
                artifact_findings=artifacts,
                mutations=sum(item["mutations"] for item in counts.values()),
                latest=last,
                progress=counts,
                reader_inputs_checked=readers,
                held=held,
            ),
            indent=2,
        )
    )


def sync_new_targets(db, out, cfg, load_seeds):
    """Adopt newly registered default targets into an existing full-target campaign."""
    seeds = load_seeds(None)
    existing = set(cfg["targets"])
    new_targets = [t for t in [*AOT_TARGETS, *MAPPED_TARGETS] if t in seeds and t not in existing]
    new_targets.extend(sorted(t for t in seeds if t not in existing and t not in new_targets))
    if not new_targets:
        return []
    for target in new_targets:
        base = out / target
        (base / "corpus").mkdir(parents=True, exist_ok=True)
        manifest = []
        for digest, (origin, data) in sorted(seeds[target].items()):
            atomic(base / "seeds" / digest, data)
            manifest.append(dict(sha256=digest, origin=origin, bytes=len(data)))
        atomic(base / "seeds.json", json.dumps(manifest).encode())
        # Bootstrap `aot-<lang>` corpus from the already-evolved `<lang>` corpus when present.
        if target.startswith("aot-"):
            src_corpus = out / target.split("-", 1)[1] / "corpus"
            if src_corpus.is_dir():
                for path in src_corpus.iterdir():
                    if path.is_file() and not path.name.startswith("."):
                        data = path.read_bytes()
                        dest = base / "corpus" / hashlib.sha1(data).hexdigest()
                        if not dest.exists():
                            atomic(dest, data)
    cfg["targets"] = [*cfg["targets"], *new_targets]
    cfg["all_targets"] = True
    with db:
        db.execute("UPDATE settings SET config=? WHERE id=1", (json.dumps(cfg),))
    return new_targets


def sync_seeds(out, targets, load_seeds):
    """Append newly checked-in seeds (such as promoted TDD regressions) into an existing campaign."""
    seeds = load_seeds(None)
    added = 0
    for target in targets:
        target_seeds = seeds.get(target)
        if not target_seeds:
            continue
        base = out / target
        seeds_dir = base / "seeds"
        if not seeds_dir.is_dir():
            continue
        manifest_path = base / "seeds.json"
        manifest = json.loads(manifest_path.read_bytes()) if manifest_path.is_file() else []
        existing = {row["sha256"] for row in manifest}
        changed = False
        for digest, (origin, data) in sorted(target_seeds.items()):
            dest = seeds_dir / digest
            if not dest.exists():
                atomic(dest, data)
                added += 1
                changed = True
            if digest not in existing:
                manifest.append(dict(sha256=digest, origin=origin, bytes=len(data)))
                existing.add(digest)
                changed = True
        if changed:
            manifest.sort(key=lambda row: row["sha256"])
            atomic(manifest_path, json.dumps(manifest).encode())
    return added


def choose_target(db, cfg, held, turn, *, exclude=()):
    """Pick the next target: first pass in priority order, then coverage-velocity + staleness weighted."""
    targets = cfg["targets"]
    blocked = set(held) | set(exclude)
    eligible = [t for t in targets if t not in blocked]
    if not eligible:
        raise RuntimeError("All campaign targets are held. See --status for the last checkpoint.")
    # First pass (tier 0): visit every target once in configured order.
    rows = db.execute(
        "SELECT target, turn, stats FROM attempts WHERE state IN ('done','failed','deferred') ORDER BY id"
    ).fetchall()
    visits = {}
    for target, row_turn, raw_stats in rows:
        stats = json.loads(raw_stats or "{}")
        info = visits.setdefault(target, {"count": 0, "last_turn": -1, "prev_edges": 0, "edges": 0, "diffs": 0})
        info["count"] += 1
        info["last_turn"] = row_turn
        if "edges" in stats:
            info["prev_edges"] = info["edges"]
            info["edges"] = max(info["edges"], stats["edges"])
        info["diffs"] = stats.get("differences", 0)
    unvisited = [t for t in eligible if t not in visits]
    if unvisited:
        return unvisited[0]
    # After every target has at least one visit, prioritize targets with active edge velocity
    # while guaranteeing fairness via staleness (turns since last visit).
    def score(target):
        info = visits[target]
        staleness = max(1, turn - info["last_turn"])
        delta_edges = max(0, info["edges"] - info["prev_edges"])
        # High velocity or active findings boost priority; staleness ensures nothing starves.
        return (delta_edges * 2.0) + (staleness * 10.0) + (25.0 if info["diffs"] > 0 else 0.0) - (info["count"] * 3.0)

    return max(eligible, key=lambda t: (score(t), -targets.index(t)))


def make_packet(tmp, out, spec):
    path = tmp / "turn.zip"
    with zipfile.ZipFile(path, "w", compression=zipfile.ZIP_DEFLATED, compresslevel=1) as z:
        z.writestr("turn.json", json.dumps(spec))
        if dict_text := build_dictionary(spec["target"]):
            z.writestr("dict.txt", dict_text)
        for directory in ("corpus", "seeds"):
            for p in (out / spec["target"] / directory).iterdir():
                if p.is_file() and not p.name.startswith("."):
                    z.write(p, directory + "/" + p.name)
    return path.relative_to(ROOT)


def store_file(base, attempt, event):
    directory, name = event["directory"], event["name"]
    data = base64.b64decode(event["data"], validate=True)
    if directory == "corpus":
        if name != hashlib.sha1(data).hexdigest():
            raise ValueError("Invalid corpus digest")
    elif directory == "findings" and re.fullmatch(r"[a-f0-9]{64}\.(input|diagnostic)", name):
        if name.endswith(".input") and name.split(".")[0] != hashlib.sha256(data).hexdigest():
            raise ValueError("Invalid finding digest")
    elif directory == "findings" and (artifact := LIBFUZZER_ARTIFACT.fullmatch(name)):
        if hashlib.sha1(data).hexdigest() != artifact.group(2):
            raise ValueError("Invalid artifact digest")
    else:
        raise ValueError("Unexpected checkpoint file")
    folder = base / directory
    if directory == "findings":
        folder = folder / str(attempt)
    dest = folder / name
    if not dest.exists():
        atomic(dest, data)


def stop_worker(proc, *, timeout=3.0):
    if proc.poll() is None:
        with contextlib.suppress(ProcessLookupError):
            os.killpg(proc.pid, signal.SIGTERM)
        try:
            proc.wait(timeout=timeout)
        except subprocess.TimeoutExpired:
            with contextlib.suppress(ProcessLookupError):
                os.killpg(proc.pid, signal.SIGKILL)
            proc.wait()


def replay_reader(db, out, cfg, spec, attempt, farm):
    target = spec["target"]
    checked = {r[0] for r in db.execute("SELECT digest FROM reader_checks WHERE target=?", (target,))}
    corpus = out / "tape/corpus"
    pending = sorted(
        (p for p in corpus.iterdir() if re.fullmatch("[a-f0-9]{40}", p.name) and p.name not in checked),
        key=lambda p: (p.stat().st_mtime_ns, p.name),
    )[:256]
    if not pending:
        if all(t in READERS for t in cfg["targets"]):
            time.sleep(5)
        return "done", "No new tape inputs"
    platform = "macos" if target == "reader-metal" else "linux"
    if not farm and target != "reader-vector" and (sys.platform == "darwin") != (platform == "macos"):
        return "deferred", "Backend requires a different operating system"
    staging = ROOT / "tmp"
    staging.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(dir=staging, prefix="reader-turn-") as tmp:
        directory = Path(tmp)
        for p in pending:
            (directory / p.name).write_bytes(p.read_bytes())
        rel = str(directory.relative_to(ROOT))
        cmd = ["nice", "-n", "19", "python3", "scripts/dev/parser_fuzz/readers.py", READERS[target], rel]
        if farm:
            selection = ["--arch", cfg["arch"], "--memory", "16"] if platform == "linux" else []
            cmd = [
                "nice",
                "-n",
                "19",
                "scripts/dev/test-remote",
                "--remote-only",
                "--os",
                platform,
                *selection,
                "--tree",
                rel,
                "--dir",
                ".",
                "--",
                *cmd,
            ]
        started = time.monotonic()
        proc = subprocess.Popen(
            cmd, cwd=ROOT, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, start_new_session=True
        )
        try:
            output, _ = proc.communicate()
        finally:
            stop_worker(proc)
        if proc.returncode in (69, 255) or "this campaign requires a device" in output:
            return "deferred", "Backend unavailable for this batch"
        count = re.search(r"(\d+) trees, (\d+) nodes", output)
        expected = {"reader-metal": "metal:", "reader-cuda": "cuda:", "reader-vector": "interpreted and jit"}[
            target
        ]
        if proc.returncode or not count or int(count[1]) != len(pending) or expected not in output.lower():
            return "failed", "Reader batch failed: " + "\n".join(output.splitlines()[-12:])
        with db:
            db.executemany(
                "INSERT OR IGNORE INTO reader_checks VALUES (?,?)", ((target, p.name) for p in pending)
            )
            db.execute(
                "UPDATE attempts SET seconds=?,stats=?,updated=? WHERE id=?",
                (
                    int(time.monotonic() - started),
                    json.dumps(dict(inputs=len(pending), nodes=int(count[2]))),
                    int(time.time()),
                    attempt,
                ),
            )
        return "done", None


def run_turn(db, out, cfg, spec, attempt, farm):
    if spec["target"] in READERS:
        return replay_reader(db, out, cfg, spec, attempt, farm)
    staging = ROOT / "tmp"
    staging.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(dir=staging, prefix="fuzz-turn-") as tmp:
        packet = make_packet(Path(tmp), out, spec)
        cmd = ["nice", "-n", "19", "python3", "scripts/dev/parser_fuzz/campaign_worker.py", str(packet)]
        if farm:
            cmd = [
                "nice",
                "-n",
                "19",
                "scripts/dev/test-remote",
                "--remote-only",
                "--os",
                "linux",
                "--arch",
                cfg["arch"],
                "--memory",
                "16",
                "--tree",
                "native/grammars/tree-sitter-sql/src",
                "--tree",
                str(packet.parent),
                "--dir",
                ".",
                "--",
                *cmd,
            ]
        # Farm build warnings can be verbose. Keep only the current worker's stderr in a service.
        worker_log = (
            (out / "worker.log").open("w") if os.environ.get("RERAIL_CAMPAIGN_SERVICE") == "1" else None
        )
        try:
            proc = subprocess.Popen(
                cmd, cwd=ROOT, stdout=subprocess.PIPE, stderr=worker_log, text=True, start_new_session=True
            )
        finally:
            if worker_log:
                worker_log.close()
        finished = None
        try:
            for line in proc.stdout:
                if not line.startswith(PREFIX) or not line.endswith("\n"):
                    continue
                event = json.loads(line[len(PREFIX) :])
                kind = event["kind"]
                if kind == "file":
                    store_file(out / spec["target"], attempt, event)
                elif kind == "built":
                    with db:
                        db.execute(
                            "UPDATE attempts SET detail=?,updated=? WHERE id=?",
                            (json.dumps(event), int(time.time()), attempt),
                        )
                elif kind == "checkpoint":
                    with db:
                        db.execute(
                            "UPDATE attempts SET seconds=?, stats=?, updated=? WHERE id=?",
                            (
                                min(event["seconds"], spec["seconds"]),
                                json.dumps(event["stats"]),
                                int(time.time()),
                                attempt,
                            ),
                        )
                    if (out / "pause.request").exists():
                        with contextlib.suppress(ProcessLookupError):
                            os.killpg(proc.pid, signal.SIGTERM)
                        # Let the worker flush its final snapshot and finished event promptly.
                        continue
                elif kind == "finished":
                    finished = event
            code = proc.wait()
            if finished and code == 0:
                if finished.get("preempted"):
                    return "paused", None
                return ("done", None) if finished["ok"] else ("failed", json.dumps(finished["detail"]))
            if (out / "pause.request").exists():
                return "paused", None
            if code in (69, 255):
                return "disconnected", f"farm exit {code}"
            return "interrupted", f"worker exit {code} before the final checkpoint"
        finally:
            proc.stdout.close()
            stop_worker(proc)


def start_service(out):
    import plistlib

    label = "org.rerail.parser-fuzz." + hashlib.sha256(os.fsencode(out)).hexdigest()[:12]
    domain = f"gui/{os.getuid()}"
    # Keep launchd's environment and state on this machine.
    plist = Path.home() / "Library/LaunchAgents" / (label + ".plist")
    contents = plistlib.dumps(
        dict(
            Label=label,
            WorkingDirectory=str(ROOT),
            Nice=19,
            RunAtLoad=True,
            KeepAlive=dict(SuccessfulExit=False),
            ThrottleInterval=60,
            ProgramArguments=[
                sys.executable,
                str(ROOT / "scripts/dev/fuzz-parsers"),
                "--continuous",
                "--out",
                str(out),
            ],
            EnvironmentVariables=dict(PATH=os.environ["PATH"], RERAIL_CAMPAIGN_SERVICE="1"),
            StandardOutPath=str(out / "service.log"),
            StandardErrorPath=str(out / "service.err"),
        )
    )
    loaded = subprocess.run(["launchctl", "print", domain + "/" + label], capture_output=True).returncode == 0
    if loaded and plist.read_bytes() != contents:
        raise ValueError(f"The loaded service has different settings: {plist}")
    atomic(plist, contents)
    if loaded:
        subprocess.run(["launchctl", "kickstart", domain + "/" + label], check=True)
    else:
        subprocess.run(["launchctl", "bootstrap", domain, str(plist)], check=True)
    print(f"Service {label} uses {out}")


def run(args, load_seeds):
    out = args.out.resolve()
    if not (out / DB).exists() and any(out.iterdir()):
        raise ValueError("Choose an empty campaign directory. Use --import-corpus to bring in earlier work.")
    with contextlib.closing(open_db(out / DB)) as db:
        cfg = initialize(db, out, args, load_seeds)
        with db:
            db.execute("UPDATE attempts SET state='interrupted' WHERE state='running'")
        pause = out / "pause.request"
        if os.environ.get("RERAIL_CAMPAIGN_SERVICE") == "1" and pause.exists():
            return 0
        pause.unlink(missing_ok=True)
        if args.launchd:
            start_service(out)
            return 0
        sync_seeds(out, cfg["targets"], load_seeds)
        finished = 0
        backoff = 2
        while args.turns is None or finished < args.turns:
            if (out / "pause.request").exists():
                return 0
            turn = db.execute(
                "SELECT COALESCE(MAX(turn),-1)+1 FROM attempts WHERE state IN ('done','failed','deferred')"
            ).fetchone()[0]
            revision = checkout_revision()
            held = {
                r[0]
                for r in db.execute(
                    "SELECT DISTINCT target FROM attempts WHERE state='failed' AND revision=?", (revision,)
                )
            }
            target = choose_target(db, cfg, held, turn)
            sync_seeds(out, [target], load_seeds)
            tier = db.execute(
                "SELECT COUNT(*) FROM attempts WHERE target=? AND state='done'", (target,)
            ).fetchone()[0]
            used = db.execute(
                "SELECT COALESCE(SUM(seconds),0) FROM attempts WHERE turn=?", (turn,)
            ).fetchone()[0]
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
                and tier % WIDE_INTERVAL == 0
            ):
                # Periodically stress >u16::MAX single-line / column / offset boundaries.
                limit = max(limit, WIDE_MAX_LEN)
            spec = dict(
                target=target,
                seed=1 + (cfg["seed"] + attempt - 2) % 2147483646,
                max_len=limit,
                literals=any(t.startswith("literal-") for t in cfg["targets"]),
                seconds=max(1, cfg["seconds"] - used),
                tier=min(tier, 12),
                distill=tier > 0 and tier % MERGE_INTERVAL == 0,
            )
            binary = getattr(args, "binary", None)
            if binary and not (args.farm or cfg["farm"]):
                spec["binary"] = str(Path(binary).resolve())
            print(
                f"Turn {turn}, attempt {attempt}, {target}, {spec['seconds']} s, tier {spec['tier']}",
                flush=True,
            )
            try:
                state, detail = run_turn(db, out, cfg, spec, attempt, args.farm or cfg["farm"])
            except (KeyboardInterrupt, SystemExit):
                with db:
                    db.execute("UPDATE attempts SET state='paused' WHERE id=?", (attempt,))
                raise
            with db:
                db.execute(
                    "UPDATE attempts SET state=?,detail=COALESCE(?,detail),updated=? WHERE id=?",
                    (state, detail, int(time.time()), attempt),
                )
            if state == "paused":
                return 0
            if state == "disconnected":
                for _ in range(backoff):
                    if (out / "pause.request").exists():
                        return 0
                    time.sleep(1)
                backoff = min(60, backoff * 2)
                continue
            if state == "interrupted":
                raise RuntimeError(detail)
            finished += 1
            backoff = 2
        return int(
            db.execute(
                "SELECT count(*) FROM attempts WHERE state='failed' OR json_extract(stats,'$.differences')>0"
            ).fetchone()[0]
            > 0
        )
