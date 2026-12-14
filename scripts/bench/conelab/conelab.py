#!/usr/bin/env python3
"""Repeatable Cone Lab runner: capture, SQL/Soufflé baselines, multi-iteration/multi-shape engine runs, and dashboard rendering.

Subcommands:
  suites                                   List configured benchmark suites
  capture  --suite ID --out DIR [opts]     Run RERAIL_CONE_CAPTURE for a suite
  baseline --suite ID --capture DIR ...    Run SQLite, Postgres, and Soufflé baselines on captured cones
  measure  --suite ID --baseline FILE ...  Measure an engine binary + env shape (kept-plan edit chain, RERAIL_STRATA_TRACE)
  import-legacy ...                        Import existing SQLite/Postgres data.json + plans into the repeatable store
  render   --data-dir DIR --out DIR        Render the multi-suite, multi-iteration comparison dashboard
"""
from __future__ import annotations

import argparse
import collections
import csv
import datetime
import glob
import json
import os
import platform
import re
import shutil
import statistics
import subprocess
import sys
import tempfile
from pathlib import Path

SCRIPT_DIR = Path(__file__).resolve().parent
REPO_ROOT = SCRIPT_DIR.parents[2]
SUITES_PATH = SCRIPT_DIR / "suites.json"
DASHBOARD_TEMPLATE = SCRIPT_DIR / "dashboard.html"

PHASE_NAMES = ["planning", "spec", "open", "run", "close", "other", "seed specs", "prep"]


def load_suites() -> dict:
    return json.loads(SUITES_PATH.read_text())


def repo_path(p: str) -> Path:
    pp = Path(p)
    return pp if pp.is_absolute() else (REPO_ROOT / pp)


def git_meta(binary: Path) -> dict:
    """Infer git sha, branch, and worktree name from a binary's enclosing repo (no usernames/hostnames)."""
    cur = binary.resolve().parent
    wt = None
    for p in [cur, *cur.parents]:
        if (p / ".git").exists():
            wt = p
            break
    if wt is None:
        return {"sha": "unknown", "branch": "unknown", "worktree": "external"}
    def git(*args: str) -> str:
        r = subprocess.run(["git", "-C", str(wt), *args], capture_output=True, text=True)
        return r.stdout.strip() if r.returncode == 0 else "unknown"
    return {
        "sha": git("rev-parse", "--short=10", "HEAD"),
        "branch": git("rev-parse", "--abbrev-ref", "HEAD"),
        "worktree": wt.name,
        "dirty": bool(git("status", "--porcelain")),
    }


def host_model() -> str:
    if sys.platform == "darwin":
        r = subprocess.run(["sysctl", "-n", "machdep.cpu.brand_string"], capture_output=True, text=True)
        if r.returncode == 0 and r.stdout.strip():
            return r.stdout.strip()
    return platform.machine()


def load_avg() -> str:
    try:
        a, b, c = os.getloadavg()
        return f"{a:.1f} {b:.1f} {c:.1f}"
    except OSError:
        return "-"


def stage_program_dir(suite: dict, scratch: Path) -> Path:
    if "program_dir" in suite:
        return repo_path(suite["program_dir"])
    # Build staging dir of symlinks for rule_list + rule_source_dir (e.g. python-317).
    dst = scratch / "rules"
    dst.mkdir(parents=True, exist_ok=True)
    src_dir = repo_path(suite["rule_source_dir"])
    names = [l.strip() for l in repo_path(suite["rule_list"]).read_text().splitlines() if l.strip() and not l.startswith("#")]
    for n in names:
        src = src_dir / f"{n}.rerail"
        if not src.is_file():
            raise FileNotFoundError(f"missing rule file: {src}")
        (dst / src.name).symlink_to(src)
    return dst


def stage_corpus_dir(suite: dict, scratch: Path, max_files_override: int | None = None, corpus_override: str | None = None) -> tuple[Path, int]:
    src = Path(corpus_override).resolve() if corpus_override else repo_path(suite["corpus"])
    if not src.is_dir():
        raise FileNotFoundError(f"corpus directory not found: {src}")
    all_files = sorted(p for p in src.rglob("*") if p.is_file() and not any(part.startswith(".") or part == "__pycache__" for part in p.relative_to(src).parts))
    max_files = suite.get("max_files", 0) if max_files_override is None else max_files_override
    if not max_files or len(all_files) <= max_files:
        return src, len(all_files)
    # Round-robin across top-level subdirectories so every area/rule-case gets representation.
    by_dir: dict[str, list[Path]] = collections.defaultdict(list)
    for f in all_files:
        rel = f.relative_to(src)
        key = rel.parts[0] if len(rel.parts) > 1 else ""
        by_dir[key].append(f)
    chosen: list[Path] = []
    keys = sorted(by_dir.keys())
    idx = 0
    while len(chosen) < max_files and keys:
        k = keys[idx % len(keys)]
        if by_dir[k]:
            chosen.append(by_dir[k].pop(0))
            idx += 1
        else:
            keys.remove(k)
    dst = scratch / "corpus"
    for f in chosen:
        rel = f.relative_to(src)
        out = dst / rel
        out.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(f, out)
    return dst, len(chosen)


def clean_base_env(extra: dict[str, str] | None = None) -> dict[str, str]:
    env = {k: v for k, v in os.environ.items() if not k.startswith("RERAIL_")}
    env.update({
        "RERAIL_GPU": "cpu",
        "RERAIL_REFERENCES": "rules",
        "RERAIL_SQL_STRICT": "1",
        "RERAIL_METAL_MAINTENANCE": "off",
        "RERAIL_RUN_MB": "20000",
        "RERAIL_FRAME_OFF": "1",
        "RERAIL_RR_LIB": str(REPO_ROOT / "docs/rule-syntax/lib"),
    })
    if extra:
        env.update(extra)
    return env


def run_engine(binary: Path, prog_dir: Path, corpus_dir: Path, out_dir: Path, env: dict[str, str], timeout_s: int = 600) -> tuple[int, str, str, float]:
    cmd = ["nice", "-n", "19", str(binary), "logic", "--metal-mb", "4096", str(prog_dir), str(corpus_dir), str(out_dir)]
    with tempfile.TemporaryFile() as f_out, tempfile.TemporaryFile() as f_err:
        p = subprocess.Popen(cmd, env=env, stdout=f_out, stderr=f_err)
        try:
            _, status, rusage = os.wait4(p.pid, 0)
        except KeyboardInterrupt:
            p.kill()
            raise
        rc = os.waitstatus_to_exitcode(status)
        cpu_ms = (rusage.ru_utime + rusage.ru_stime) * 1e3
        f_out.seek(0)
        f_err.seek(0)
        return rc, f_out.read().decode("utf-8", errors="replace"), f_err.read().decode("utf-8", errors="replace"), cpu_ms


def base_rel(name: str) -> str:
    name = name.split("(")[0].strip()
    return name[:-6] if name.endswith("_rr_dk") else name


def cones_of(run_dir: Path) -> list[dict]:
    out = []
    f = run_dir / "cones.tsv"
    if not f.is_file():
        return out
    started = False
    for l in f.read_text().splitlines():
        if l.startswith("# program"):
            if started:
                break
            started = True
            continue
        cols = l.split("\t")
        if len(cols) < 10 or cols[0] == "cone":
            continue
        out.append({
            "n": int(cols[0]),
            "found": cols[1],
            "exits": cols[8].split(),
            "rels": cols[9].split(),
        })
    return out


def discover_stage_runs(capture_dir: Path) -> list[Path]:
    """Return unique-program run-N directories whose own rows contain at least one cone exit."""
    runs = sorted(capture_dir.glob("run-*"), key=lambda p: int(p.name.split("-")[1]) if p.name.split("-")[1].isdigit() else 999999)
    seen_rules: set[bytes] = set()
    chosen: list[Path] = []
    for r in runs:
        rf = r / "rules.tsv"
        cf = r / "cones.tsv"
        if not rf.is_file() or not cf.is_file():
            continue
        rb = rf.read_bytes()
        if rb in seen_rules:
            continue
        cones = cones_of(r)
        if not cones:
            continue
        # Keep if any run sharing these rules made rows for any exit.
        rows_dir = r / "rows"
        if not rows_dir.is_dir():
            continue
        seen_rules.add(rb)
        chosen.append(r)
    return chosen


def pg_tree(node: dict) -> list:
    label = node.get("Node Type", "")
    if "Join Type" in node and node["Join Type"] != "Inner":
        label = f"{node['Join Type']} {label}"
    detail = []
    for k in ("Relation Name", "CTE Name", "Index Name", "Hash Cond", "Merge Cond", "Index Cond", "Join Filter", "Filter", "Subplan Name"):
        if k in node:
            detail.append(f"{k.split()[0].lower()}: {node[k]}")
    loops = node.get("Actual Loops", 1)
    return [
        label,
        "; ".join(detail)[:240],
        node.get("Plan Rows", 0),
        round(node.get("Actual Rows", 0) * loops),
        loops,
        round(node.get("Actual Total Time", 0) * loops, 3),
        [pg_tree(c) for c in node.get("Plans", [])],
    ]


def load_pg_plan(path: Path) -> list | None:
    try:
        steps = json.loads(path.read_text())
    except Exception:
        return None
    out = []
    for s in steps:
        p = s["plan"][0]
        jit = p.get("JIT", {})
        out.append({
            "step": s["step"],
            "exec_ms": p.get("Execution Time"),
            "plan_ms": p.get("Planning Time"),
            "jit": {"functions": jit.get("Functions"), "ms": round(jit.get("Timing", {}).get("Total", 0), 1)} if jit else None,
            "tree": pg_tree(p["Plan"]),
        })
    return out


def load_sqlite_plan(path: Path) -> list | None:
    try:
        steps = json.loads(path.read_text())
    except Exception:
        return None
    out = []
    for s in steps:
        kids = collections.defaultdict(list)
        detail = {}
        for i, p, d in s["nodes"]:
            kids[p].append(i)
            detail[i] = d
        def mk(i: int) -> list:
            return [detail[i], "", None, None, None, None, [mk(c) for c in kids[i]]]
        out.append({"step": s["step"], "tree": [mk(c) for c in kids[0]]})
    return out


def load_souffle_plan(path: Path) -> dict | None:
    try:
        return json.loads(path.read_text())
    except Exception:
        return None


def parse_rerail_plans(profile_txt: Path) -> dict:
    if not profile_txt.is_file():
        return {}
    lines = profile_txt.read_text(errors="replace").splitlines()
    try:
        i = next(k for k, l in enumerate(lines) if l.startswith("== Plan (EXPLAIN ANALYZE)"))
    except StopIteration:
        return {}
    res: dict = {}
    cur = None
    rule = None
    for l in lines[i + 1:]:
        if l.startswith("=="):
            break
        m = re.match(r"Stratum (\S+)", l)
        if m:
            cur = res.setdefault(m[1], [])
            rule = None
            continue
        if cur is None:
            continue
        m = re.match(r"\s+-> rule #(\d+) \((\w+) ([^)]*)\)\s+\(est work=(\S+) rows=(\S+)\)", l)
        if m:
            rule = {"rule": m[1], "kind": m[2], "head": m[3], "steps": []}
            cur.append(rule)
            continue
        m = re.match(r"\s+(\d+)\. (.{46,}?)\s{2,}(\S.*?)\s{2,}.*?est\s+([\d.]+)\s+actual (\d+) -> (\d+) cpu ([\d.]+) ms", l)
        if m and rule is not None:
            rule["steps"].append([m[2].strip(), m[3].strip(), float(m[4]), int(m[5]), int(m[6]), float(m[7])])
    return res


def parse_spans_tsv(spans_tsv: Path) -> dict:
    res = collections.defaultdict(lambda: collections.defaultdict(float))
    if not spans_tsv.is_file():
        return res
    for r in csv.DictReader(spans_tsv.open(), delimiter="\t"):
        segs = r["path"].split("/")
        for k, s in enumerate(segs):
            if s.startswith("stratum "):
                st = s[len("stratum "):].split(" (")[0]
                if k == len(segs) - 1:
                    res[st]["total"] += float(r["cpu_s"])
                    res[st]["own"] += float(r["own_s"])
                elif k == len(segs) - 2:
                    res[st][segs[-1]] += float(r["cpu_s"])
                break
    return res


def parse_strata_trace(trace_path: Path) -> tuple[dict[str, list[float]], str, int]:
    """Parse RERAIL_STRATA_TRACE (both 23-col phase-split format and legacy 18-col sibling format).

    Returns ({stratum_first_rel: [planning, spec, open, run, close, other, seed_specs, prep]}, format_kind, run_count).
    Each stratum keeps its largest execution in the trace (matching the capture's largest sighting).
    """
    best: dict[str, list[float]] = {}
    fmt = "phase23"
    runs = 0
    for l in trace_path.read_text(errors="replace").splitlines():
        c = l.split("\t")
        if c[0] == "run":
            runs += 1
            continue
        if c[0] != "s":
            continue
        name = c[8]
        if len(c) >= 23 and "," in c[21] and "," in c[22]:
            jp = [float(x) for x in c[21].split(",")]
            lp = [float(x) for x in c[22].split(",")]
            ph = [jp[k] + lp[k] for k in range(6)]
            # [planning, spec, open, run, close, other, seed specs, prep]
            parts = ph[1:] + [ph[0], float(c[18]), float(c[19])]
        else:
            fmt = "legacy18"
            # Legacy format: c[11] = job own CPU (s); if 0 (ran on loop thread), fall back to wall c[4]-c[3] if >=0.
            own = float(c[11]) if len(c) > 11 else 0.0
            if own <= 0.0 and len(c) > 4:
                a, b = float(c[3]), float(c[4])
                if a >= 0 and b >= a:
                    own = b - a
            parts = [0.0, 0.0, 0.0, own, 0.0, 0.0, 0.0, 0.0]
        if name not in best or sum(parts) > sum(best[name]):
            best[name] = parts
    return best, fmt, runs


def map_strata_to_cones(cones: list[dict], strata_names: set[str], rerail_plans: dict) -> dict[str, str]:
    """Map each stratum name to the smallest cone holding one of its relations."""
    rel_cone: dict[str, str] = {}
    for c in sorted(cones, key=lambda x: -len(x["rels"])):
        for r in c["rels"]:
            rel_cone[base_rel(r)] = c["n"]
    st_cone: dict[str, str] = {}
    for st in strata_names:
        for part in st.split("/"):
            b = base_rel(part)
            if b in rel_cone:
                st_cone[st] = rel_cone[b]
                break
    for _ in range(3):
        for st, rules in rerail_plans.items():
            if st not in st_cone:
                continue
            for rule in rules:
                for step in rule["steps"]:
                    dep = base_rel(step[0].lstrip("!"))
                    for h in strata_names:
                        if h not in st_cone and dep in [base_rel(p) for p in h.split("/")]:
                            st_cone[h] = st_cone[st]
    return st_cone


# ---------------------------------------------------------------------------------------------------------------------
# Subcommands

def cmd_suites(_args: argparse.Namespace) -> None:
    suites = load_suites()
    for sid, s in suites.items():
        print(f"{sid:18s}  {s['title']}  (max_files={s.get('max_files', 0)}, max_cones={s.get('max_cones', 0)})")


def cmd_capture(args: argparse.Namespace) -> None:
    suites = load_suites()
    suite = suites[args.suite]
    binary = Path(args.bin).resolve()
    out_dir = Path(args.out).resolve()
    out_dir.mkdir(parents=True, exist_ok=True)
    cap_dir = out_dir / "capture"
    if cap_dir.exists():
        shutil.rmtree(cap_dir)
    cap_dir.mkdir(mode=0o700, parents=True)

    with tempfile.TemporaryDirectory(prefix="conelab-cap-") as td:
        scratch = Path(td)
        prog_dir = stage_program_dir(suite, scratch)
        corpus_dir, n_files = stage_corpus_dir(suite, scratch, args.max_files, args.corpus)
        # Persist a copy of the sliced corpus beside the capture if sliced, so `--corpus` during baseline matches identically.
        if suite.get("max_files", 0) or args.max_files:
            kept_corpus = out_dir / "corpus"
            if kept_corpus.exists():
                shutil.rmtree(kept_corpus)
            shutil.copytree(corpus_dir, kept_corpus)
            corpus_used = kept_corpus
        else:
            corpus_used = corpus_dir

        env = clean_base_env({
            "RERAIL_CONES": "rules",
            "RERAIL_CONE_CAPTURE": str(cap_dir),
            "RERAIL_TAPE_CACHE": str(scratch / "cache.sqlite"),
            "RERAIL_IMAGE_STORE": str(scratch / "img"),
            "RERAIL_COSTS": str(scratch / "costs.sqlite"),
        })
        os.umask(0o077)
        print(f"[capture] suite={args.suite} files={n_files} bin={binary}", flush=True)
        rc, _out, err, _cpu = run_engine(binary, prog_dir, corpus_used, scratch / "out", env, timeout_s=args.timeout)
        if rc != 0:
            print(err[-1200:], file=sys.stderr)
            raise SystemExit(f"capture failed with rc={rc}")
        stages = discover_stage_runs(cap_dir)
        meta = {
            "suite": args.suite,
            "files": n_files,
            "corpus": str(corpus_used),
            "binary": str(binary),
            "git": git_meta(binary),
            "stages": [s.name for s in stages],
            "timestamp": datetime.datetime.now(datetime.timezone.utc).isoformat(),
        }
        (out_dir / "capture.meta.json").write_text(json.dumps(meta, indent=2) + "\n")
        print(f"[capture] done: {len(stages)} stage runs ({', '.join(s.name for s in stages)}) in {cap_dir}", flush=True)


def select_representative_cones(cones: list[dict], max_cones: int, weights: dict[str, float] | None = None) -> set[str]:
    """Select up to max_cones: top 2/3 by weight (engine CPU or relation count) + 1/3 evenly spaced across the rest."""
    if not max_cones or len(cones) <= max_cones:
        return {c["id"] for c in cones}
    def score(c: dict) -> tuple[float, int]:
        w = weights.get(c["id"], 0.0) if weights else 0.0
        return (w, len(c["rels"]))
    ranked = sorted(cones, key=score, reverse=True)
    n_top = (max_cones * 2) // 3
    picked = ranked[:n_top]
    rest = ranked[n_top:]
    n_rest = max_cones - len(picked)
    if n_rest > 0 and rest:
        step = max(1, len(rest) // n_rest)
        picked.extend(rest[::step][:n_rest])
    return {c["id"] for c in picked}


def cmd_baseline(args: argparse.Namespace) -> None:
    suites = load_suites()
    suite = suites[args.suite]
    join_lab = Path(args.join_lab).resolve()
    cap_root = Path(args.capture).resolve()
    cap_dir = cap_root / "capture" if (cap_root / "capture").is_dir() else cap_root
    out_dir = Path(args.out).resolve()
    out_dir.mkdir(parents=True, exist_ok=True)

    meta_file = cap_root / "capture.meta.json"
    if args.corpus:
        corpus_dir = Path(args.corpus).resolve()
    elif meta_file.is_file():
        corpus_dir = Path(json.loads(meta_file.read_text())["corpus"])
    else:
        corpus_dir = repo_path(suite["corpus"])

    stage_runs = discover_stage_runs(cap_dir)
    if args.stages:
        want_stages = {f"run-{s}" if not s.startswith("run-") else s for s in args.stages.split(",")}
        stage_runs = [r for r in stage_runs if r.name in want_stages]

    all_cones: list[dict] = []
    for rdir in stage_runs:
        rid = rdir.name.replace("run-", "")
        rows_dir = rdir / "rows"
        for c in cones_of(rdir):
            # Only consider cones whose exits were actually made in this stage run so `--max-cones` slots aren't wasted.
            made_here = any((rows_dir / f"{e}.tsv").is_file() or (rows_dir / f"{e}_rr_dk.tsv").is_file() for e in c["exits"])
            if not made_here:
                continue
            c["id"] = f"{rid}.{c['n']}"
            c["stage"] = rid
            c["capture"] = str(rdir)
            all_cones.append(c)

    # Optional weight map from an existing engine snapshot so `--max-cones` focuses on the heaviest real cones.
    weights: dict[str, float] | None = None
    if args.rank_by:
        snap = json.loads(Path(args.rank_by).read_text())
        weights = {k: v["cpu"] for k, v in snap.get("cones", {}).items() if v.get("cpu") is not None}

    max_cones = suite.get("max_cones", 0) if args.max_cones is None else args.max_cones
    selected_ids = select_representative_cones(all_cones, max_cones, weights)
    print(f"[baseline] suite={args.suite} stages={[r.name for r in stage_runs]} cones={len(selected_ids)}/{len(all_cones)} engines={args.engines}", flush=True)

    engines_list = [e.strip() for e in args.engines.split(",") if e.strip()]
    # Separate souffle-c so we can cap it independently (compiling C++ takes ~8-12s/cone).
    souffle_c_in = "souffle-c" in engines_list
    fast_engines = [e for e in engines_list if e != "souffle-c"]
    sc_max = suite.get("souffle_c_max_cones", 30) if args.souffle_c_max is None else args.souffle_c_max
    sc_ids = select_representative_cones([c for c in all_cones if c["id"] in selected_ids], sc_max, weights) if souffle_c_in else set()

    timeout_s = args.timeout or suite.get("timeout_s", 45)
    lab_results: dict[str, dict] = collections.defaultdict(dict)

    def run_lab_batch(rdir: Path, cone_nums: list[int], engs: list[str], tag: str) -> None:
        if not cone_nums or not engs:
            return
        tsv_out = out_dir / f"raw-{args.suite}-{rdir.name}-{tag}.tsv"
        cmd = [
            "nice", "-n", "19", str(join_lab), "cones", str(rdir),
            "--corpus", str(corpus_dir),
            "--all",
            "--cones", ",".join(str(n) for n in sorted(cone_nums)),
            "--engines", ",".join(engs),
            "--repeat", str(args.repeat),
            "--jobs", str(args.jobs),
            "--timeout", str(timeout_s),
        ]
        run_env = dict(os.environ)
        if any(e.startswith("pg") for e in engs):
            cmd.extend(["--pg", args.pg, "--pg-db", f"cl_{args.suite.replace('-', '_')}"])
            run_env.setdefault("PGUSER", "postgres")
            run_env.setdefault("PGPASSWORD", "postgres")
        print(f"  running {rdir.name} ({len(cone_nums)} cones) [{','.join(engs)}] ...", flush=True)
        with tsv_out.open("w") as f:
            r = subprocess.run(cmd, env=run_env, stdin=subprocess.DEVNULL, stdout=f, stderr=subprocess.PIPE, text=True)
        if r.returncode != 0:
            print(f"  WARNING {rdir.name} rc={r.returncode}: {r.stderr[-400:]}", file=sys.stderr)
        rid = rdir.name.replace("run-", "")
        for row in csv.DictReader(tsv_out.open(), delimiter="\t"):
            eng = row.get("engine")
            chk = row.get("check")
            if not eng or eng == "-" or chk is None:
                continue
            cid = f"{rid}.{row['cone']}"
            ok = chk.startswith("ok")
            lab_results[cid][eng] = {
                "first": float(row["first_ms"]) if ok else None,
                "second": float(row["cpu_ms"]) if ok else None,
                "wall": float(row["wall_ms"]) if ok else None,
                "rows": int(row["rows"]) if ok else None,
                "check": chk,
            }

    for rdir in stage_runs:
        rid = rdir.name.replace("run-", "")
        nums = [c["n"] for c in all_cones if c["stage"] == rid and c["id"] in selected_ids]
        run_lab_batch(rdir, nums, fast_engines, "fast")
        if souffle_c_in:
            sc_nums = [c["n"] for c in all_cones if c["stage"] == rid and c["id"] in sc_ids]
            run_lab_batch(rdir, sc_nums, ["souffle-c"], "soufflec")

    # Filter duplicate cones made by an earlier stage.
    kept_cones = [c for c in all_cones if c["id"] in selected_ids]
    made_elsewhere = {
        c["id"] for c in kept_cones
        if lab_results.get(c["id"]) and all("kept no rows of its exits" in v["check"] for v in lab_results[c["id"]].values())
    }
    held = {base_rel(x) for c in kept_cones if c["id"] not in made_elsewhere for x in c["rels"] + c["exits"]}
    dup = {i for i in made_elsewhere if all(base_rel(x) in held for x in next(c for c in kept_cones if c["id"] == i)["exits"])}
    kept_cones = [c for c in kept_cones if c["id"] not in dup]

    # Collect plans per stage into separate JSON files.
    plans_by_stage: dict[str, dict] = collections.defaultdict(dict)
    out_cones = []
    plan_engines = ("sqlite", "pg", "pg-jit", "pg-spike", "pg-steps", "pg-nojit", "pg-spike-nojit", "pg-steps-nojit", "souffle", "souffle-c")
    for c in kept_cones:
        labdir = Path(c["capture"]) / "lab" / ",".join(c["exits"])[:80]
        p = {}
        for eng in plan_engines:
            pf = labdir / f"{eng}.plan.json"
            if not pf.is_file():
                continue
            if eng == "sqlite":
                p[eng] = load_sqlite_plan(pf)
            elif eng.startswith("souffle"):
                p[eng] = load_souffle_plan(pf)
            else:
                p[eng] = load_pg_plan(pf)
        plans_by_stage[c["stage"]][c["id"]] = p
        out_cones.append({
            "n": c["id"],
            "stage": c["stage"],
            "found": c["found"],
            "exits": c["exits"],
            "rels": c["rels"],
            "engines": dict(lab_results.get(c["id"], {})),
        })

    for st, pmap in plans_by_stage.items():
        (out_dir / f"plans-{args.suite}-{st}.json").write_text(json.dumps(pmap, separators=(",", ":")))

    baseline = {
        "suite": args.suite,
        "title": suite["title"],
        "short": suite.get("short", args.suite),
        "description": suite.get("description", ""),
        "stages": suite.get("stages", {}),
        "corpus": str(corpus_dir),
        "host": host_model(),
        "load": load_avg(),
        "timestamp": datetime.datetime.now(datetime.timezone.utc).isoformat(),
        "cones": out_cones,
    }
    bpath = out_dir / f"baseline-{args.suite}.json"
    bpath.write_text(json.dumps(baseline, separators=(",", ":")))
    print(f"[baseline] wrote {bpath} ({len(out_cones)} cones, {len(plans_by_stage)} plan files)", flush=True)


def cmd_measure(args: argparse.Namespace) -> None:
    suites = load_suites()
    suite = suites[args.suite]
    binary = Path(args.bin).resolve()
    baseline = json.loads(Path(args.baseline).read_text())
    out_path = Path(args.out).resolve()
    out_path.parent.mkdir(parents=True, exist_ok=True)

    extra_env: dict[str, str] = {}
    for kv in args.env or []:
        k, v = kv.split("=", 1)
        extra_env[k] = v

    with tempfile.TemporaryDirectory(prefix="conelab-meas-") as td:
        scratch = Path(td)
        prog_dir = stage_program_dir(suite, scratch)
        if args.corpus:
            corpus_dir = Path(args.corpus).resolve()
            n_files = sum(1 for p in corpus_dir.rglob("*") if p.is_file())
        elif Path(baseline.get("corpus", "")).is_dir():
            corpus_dir = Path(baseline["corpus"])
            n_files = sum(1 for p in corpus_dir.rglob("*") if p.is_file())
        else:
            corpus_dir, n_files = stage_corpus_dir(suite, scratch, args.max_files)

        base_env = clean_base_env(extra_env)
        base_env["RERAIL_COSTS"] = str(scratch / "costs.sqlite")
        os.umask(0o077)

        # Warmup run 0: populates costs.sqlite and initial tape cache (c0.sqlite).
        c0 = scratch / "c0.sqlite"
        img0 = scratch / "img0"
        env0 = dict(base_env, RERAIL_TAPE_CACHE=str(c0), RERAIL_IMAGE_STORE=str(img0))
        print(f"[measure] {args.label} | suite={args.suite} files={n_files} runs={args.runs} mode={args.mode} env={extra_env}", flush=True)
        rc, _, err0, _ = run_engine(binary, prog_dir, corpus_dir, scratch / "out0", env0, timeout_s=args.timeout)
        if rc != 0:
            print(err0[-1000:], file=sys.stderr)
            raise SystemExit(f"warmup run failed rc={rc}")

        per_run_traces: list[dict[str, list[float]]] = []
        proc_cpus: list[float] = []
        trace_fmt = "phase23"
        prev_cache = c0

        for k in range(1, args.runs + 1):
            ck = scratch / f"c{k}.sqlite"
            imgk = scratch / f"img{k}"
            outk = scratch / f"out{k}"
            tracek = scratch / f"strata-{k}.tsv"
            if args.mode == "edit":
                # Copy previous tape cache (chain) so kept plans persist, edit every file (+k newlines), memos off.
                for f in scratch.glob(f"{prev_cache.name}*"):
                    dst_f = scratch / (ck.name + f.name[len(prev_cache.name):])
                    if f.is_dir():
                        shutil.copytree(f, dst_f)
                    else:
                        shutil.copy2(f, dst_f)
                corp_k = scratch / f"corp{k}"
                shutil.copytree(corpus_dir, corp_k)
                for fp in corp_k.rglob("*"):
                    if fp.is_file():
                        with fp.open("ab") as fh:
                            fh.write(b"\n" * k)
                envk = dict(
                    base_env,
                    RERAIL_TAPE_CACHE=str(ck),
                    RERAIL_IMAGE_STORE=str(imgk),
                    RERAIL_STRATA_TRACE=str(tracek),
                    RERAIL_CORPUS_MEMO="off",
                    RERAIL_CROSS_MEMO="off",
                )
            else:
                corp_k = corpus_dir
                envk = dict(
                    base_env,
                    RERAIL_TAPE_CACHE=str(ck),
                    RERAIL_IMAGE_STORE=str(imgk),
                    RERAIL_STRATA_TRACE=str(tracek),
                )
            rc, _, errk, cpu_ms = run_engine(binary, prog_dir, corp_k, outk, envk, timeout_s=args.timeout)
            if rc != 0:
                print(errk[-800:], file=sys.stderr)
                raise SystemExit(f"timed run {k} failed rc={rc}")
            proc_cpus.append(cpu_ms)
            if tracek.is_file():
                parsed, fmt, _nruns = parse_strata_trace(tracek)
                trace_fmt = fmt
                per_run_traces.append(parsed)
            prev_cache = ck
            shutil.rmtree(outk, ignore_errors=True)
            shutil.rmtree(imgk, ignore_errors=True)
            if args.mode == "edit":
                shutil.rmtree(corp_k, ignore_errors=True)

        # One separate profiled run (untimed) to get Rerail EXPLAIN ANALYZE plans and stratum mapping.
        rerail_plans = {}
        spans = {}
        if not args.no_profile:
            prof_dir = scratch / "prof"
            prof_dir.mkdir(mode=0o700)
            cp = scratch / "cp.sqlite"
            for f in scratch.glob(f"{prev_cache.name}*"):
                dst_f = scratch / (cp.name + f.name[len(prev_cache.name):])
                if f.is_dir():
                    shutil.copytree(f, dst_f)
                else:
                    shutil.copy2(f, dst_f)
            corp_p = scratch / "corp_p"
            shutil.copytree(corpus_dir, corp_p)
            for fp in corp_p.rglob("*"):
                if fp.is_file():
                    with fp.open("ab") as fh:
                        fh.write(b"\n" * (args.runs + 1))
            envp = dict(
                base_env,
                RERAIL_TAPE_CACHE=str(cp),
                RERAIL_IMAGE_STORE=str(scratch / "imgp"),
                RERAIL_PROFILE=str(prof_dir),
                RERAIL_CORPUS_MEMO="off",
                RERAIL_CROSS_MEMO="off",
            )
            rc, _, _, _ = run_engine(binary, prog_dir, corp_p, scratch / "outp", envp, timeout_s=args.timeout)
            if rc == 0:
                rerail_plans = parse_rerail_plans(prof_dir / "profile.txt")
                spans = parse_spans_tsv(prof_dir / "spans.tsv")

    # Best-of-N per stratum from RERAIL_STRATA_TRACE.
    all_traced = set().union(*per_run_traces) if per_run_traces else set()
    best_stratum: dict[str, list[float]] = {}
    for st in all_traced:
        cands = [t[st] for t in per_run_traces if st in t]
        best_stratum[st] = min(cands, key=sum)

    # Map strata to baseline cones (using both traced strata and profile span strata).
    all_strata_names = set(all_traced) | set(spans.keys()) | set(rerail_plans.keys())
    st_cone = map_strata_to_cones(baseline["cones"], all_strata_names, rerail_plans)

    # Also build fallback mapping by first relation name (`st.split('/')[0]`).
    cone_results: dict[str, dict] = {}
    cone_plans: dict[str, list] = {}
    for c in baseline["cones"]:
        cid = c["n"]
        mine = sorted(st for st, n in st_cone.items() if n == cid)
        if not mine:
            continue
        # Match traced rows (keyed by first relation of stratum).
        firsts = sorted({st.split("/")[0] for st in mine})
        traced_hits = [f for f in firsts if f in best_stratum]
        if traced_hits:
            parts_vec = [sum(best_stratum[f][i] for f in traced_hits) * 1e3 for i in range(len(PHASE_NAMES))]
            cpu_ms = sum(parts_vec)
            cone_results[cid] = {
                "cpu": round(cpu_ms, 4),
                "parts": {PHASE_NAMES[i]: round(parts_vec[i], 4) for i in range(len(PHASE_NAMES))},
                "strata": traced_hits,
                "missing": len(firsts) - len(traced_hits),
            }
        elif spans:
            tot = sum(spans.get(st, {}).get("total", 0.0) for st in mine) * 1e3
            if tot > 0:
                cone_results[cid] = {"cpu": round(tot, 4), "parts": {}, "strata": mine, "source": "spans"}
        if rerail_plans:
            cp = [{"stratum": st, "rules": rerail_plans[st]} for st in mine if st in rerail_plans]
            if cp:
                cone_plans[cid] = cp

    snap = {
        "label": args.label,
        "suite": args.suite,
        "mode": args.mode,
        "runs": args.runs,
        "trace_format": trace_fmt,
        "env": extra_env,
        "notes": args.notes or "",
        "git": git_meta(binary),
        "host": host_model(),
        "load": load_avg(),
        "timestamp": datetime.datetime.now(datetime.timezone.utc).isoformat(),
        "process_cpu_ms": round(min(proc_cpus), 1) if proc_cpus else None,
        "process_cpu_all_ms": [round(x, 1) for x in proc_cpus],
        "cones": cone_results,
        "plans": cone_plans,
    }
    out_path.write_text(json.dumps(snap, separators=(",", ":")))

    # Print concise summary vs SQLite and Soufflé.
    sq_tot = eng_tot = 0.0
    sq_lost = 0
    sq_excess = 0.0
    for c in baseline["cones"]:
        cid = c["n"]
        r = cone_results.get(cid)
        sq = (c["engines"].get("sqlite") or {}).get("second")
        if r and sq is not None:
            eng_tot += r["cpu"]
            sq_tot += sq
            if r["cpu"] > sq:
                sq_lost += 1
                sq_excess += r["cpu"] - sq
    print(
        f"[measure] wrote {out_path.name}: {len(cone_results)} cones traced ({trace_fmt}) | "
        f"eng={eng_tot:.1f}ms vs sqlite={sq_tot:.1f}ms | lost={sq_lost} (excess {sq_excess:.1f}ms) | "
        f"proc_cpu={snap['process_cpu_ms']}ms",
        flush=True,
    )


def cmd_import_legacy(args: argparse.Namespace) -> None:
    """Import existing SQLite/Postgres baseline + plans from the Claude scratchpad page/ dir and optionally merge Soufflé TSVs."""
    suites = load_suites()
    suite = suites[args.suite]
    src_dir = Path(args.src_dir).resolve()
    out_dir = Path(args.out).resolve()
    out_dir.mkdir(parents=True, exist_ok=True)
    data = json.loads((src_dir / "data.json").read_text())[args.corpus_key]

    # Optionally merge extra TSVs (e.g. newly run souffle / souffle-c TSVs, formatted stage=file).
    extra: dict[str, dict] = collections.defaultdict(dict)
    extra_plan_dirs: dict[str, Path] = {}
    for item in args.merge_tsv or []:
        st, tsv_path = item.split("=", 1)
        for row in csv.DictReader(open(tsv_path), delimiter="\t"):
            eng = row.get("engine")
            chk = row.get("check")
            if not eng or eng == "-" or chk is None:
                continue
            cid = f"{st}.{row['cone']}"
            ok = chk.startswith("ok")
            extra[cid][eng] = {
                "first": float(row["first_ms"]) if ok else None,
                "second": float(row["cpu_ms"]) if ok else None,
                "wall": float(row["wall_ms"]) if ok else None,
                "rows": int(row["rows"]) if ok else None,
                "check": chk,
            }
    for item in args.merge_capture or []:
        st, cap_stage_dir = item.split("=", 1)
        extra_plan_dirs[st] = Path(cap_stage_dir)

    cones = []
    for c in data["cones"]:
        cid = c["n"]
        st = cid.split(".")[0]
        engs = {k: v for k, v in c["engines"].items() if k != "rerail"}
        engs.update(extra.get(cid, {}))
        cones.append({
            "n": cid,
            "stage": st,
            "found": c["found"],
            "exits": c["exits"],
            "rels": c["rels"],
            "engines": engs,
        })

    # Copy & augment plan files per stage.
    stages = sorted({c["stage"] for c in cones})
    for st in stages:
        src_pf = src_dir / f"plans-{args.corpus_key}-{st}.json"
        pmap = json.loads(src_pf.read_text()) if src_pf.is_file() else {}
        if st in extra_plan_dirs:
            for c in cones:
                if c["stage"] != st:
                    continue
                labdir = extra_plan_dirs[st] / "lab" / ",".join(c["exits"])[:80]
                for eng in ("souffle", "souffle-c"):
                    pf = labdir / f"{eng}.plan.json"
                    if pf.is_file():
                        pmap.setdefault(c["n"], {})[eng] = load_souffle_plan(pf)
        (out_dir / f"plans-{args.suite}-{st}.json").write_text(json.dumps(pmap, separators=(",", ":")))

    baseline = {
        "suite": args.suite,
        "title": suite["title"],
        "short": suite.get("short", args.suite),
        "description": suite.get("description", ""),
        "stages": suite.get("stages", {}),
        "corpus": str(repo_path(suite["corpus"])),
        "host": host_model(),
        "load": load_avg(),
        "timestamp": datetime.datetime.now(datetime.timezone.utc).isoformat(),
        "cones": cones,
    }
    bpath = out_dir / f"baseline-{args.suite}.json"
    bpath.write_text(json.dumps(baseline, separators=(",", ":")))
    print(f"[import-legacy] wrote {bpath} ({len(cones)} cones, stages={stages})", flush=True)


def cmd_render(args: argparse.Namespace) -> None:
    data_dir = Path(args.data_dir).resolve()
    out_dir = Path(args.out).resolve()
    out_dir.mkdir(parents=True, exist_ok=True)

    baselines = sorted(data_dir.glob("baseline-*.json"))
    if not baselines:
        raise SystemExit(f"no baseline-*.json files in {data_dir}")

    def _js_safe(obj: object) -> str:
        return json.dumps(obj, separators=(",", ":")).replace("</", "<\\/")

    manifest_suites = []
    bundle_suites = {}
    for bp in baselines:
        b = json.loads(bp.read_text())
        sid = b["suite"]
        # Load all engine snapshots for this suite.
        runs_dir = data_dir / "runs" / sid
        snaps = []
        run_plans_by_stage: dict[str, dict[str, dict]] = collections.defaultdict(lambda: collections.defaultdict(dict))
        if runs_dir.is_dir():
            for rp in sorted(runs_dir.glob("*.json")):
                s = json.loads(rp.read_text())
                slug = rp.stem
                plans = s.pop("plans", {})
                for cid, pl in plans.items():
                    st = cid.split(".")[0]
                    run_plans_by_stage[st][cid][f"run:{slug}"] = pl
                s["id"] = slug
                snaps.append(s)

        # Copy & merge plan files for each stage (both .json for HTTP and .js for file:// script-tag loading).
        for pf in sorted(data_dir.glob(f"plans-{sid}-*.json")):
            st = pf.stem.split(f"plans-{sid}-", 1)[1]
            pmap = json.loads(pf.read_text())
            for cid, rmap in run_plans_by_stage.get(st, {}).items():
                pmap.setdefault(cid, {}).update(rmap)
            raw = _js_safe(pmap)
            (out_dir / pf.name).write_text(raw)
            (out_dir / f"{pf.stem}.js").write_text(
                f"window.__CONELAB_PLANS__=window.__CONELAB_PLANS__||{{}};window.__CONELAB_PLANS__[{json.dumps(f'{sid}:{st}')}]={raw};\n"
            )

        suite_bundle = {
            "suite": sid,
            "title": b["title"],
            "short": b.get("short", sid),
            "description": b.get("description", ""),
            "stages": b.get("stages", {}),
            "host": b.get("host", ""),
            "timestamp": b.get("timestamp", ""),
            "cones": b["cones"],
            "runs": snaps,
        }
        (out_dir / f"suite-{sid}.json").write_text(json.dumps(suite_bundle, separators=(",", ":")))
        bundle_suites[sid] = suite_bundle
        manifest_suites.append({
            "id": sid,
            "title": b["title"],
            "short": b.get("short", sid),
            "cones": len(b["cones"]),
            "runs": [{"id": s["id"], "label": s["label"], "sha": s.get("git", {}).get("sha", ""), "worktree": s.get("git", {}).get("worktree", "")} for s in snaps],
        })

    manifest = {
        "generated": datetime.datetime.now(datetime.timezone.utc).isoformat(),
        "suites": manifest_suites,
    }
    (out_dir / "manifest.json").write_text(json.dumps(manifest, indent=2) + "\n")
    (out_dir / "data-bundle.js").write_text(
        f"window.__CONELAB__={_js_safe({'manifest': manifest, 'suites': bundle_suites})};\n"
    )
    shutil.copy2(DASHBOARD_TEMPLATE, out_dir / "index.html")
    print(f"[render] dashboard ready at {out_dir / 'index.html'} ({len(manifest_suites)} suites)", flush=True)


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = ap.add_subparsers(dest="cmd", required=True)

    sub.add_parser("suites", help="List configured suites")

    p_cap = sub.add_parser("capture", help="Capture cones for a suite")
    p_cap.add_argument("--suite", required=True)
    p_cap.add_argument("--bin", default=str(REPO_ROOT / "target/profiling/rerail-engine"))
    p_cap.add_argument("--out", required=True)
    p_cap.add_argument("--corpus")
    p_cap.add_argument("--max-files", type=int)
    p_cap.add_argument("--timeout", type=int, default=600)

    p_base = sub.add_parser("baseline", help="Run SQLite, Postgres, and Soufflé baselines")
    p_base.add_argument("--suite", required=True)
    p_base.add_argument("--capture", required=True)
    p_base.add_argument("--out", required=True)
    p_base.add_argument("--join-lab", default=str(REPO_ROOT / "target/debug/join-lab"))
    p_base.add_argument("--engines", default="sqlite,pg-nojit,pg-steps-nojit,souffle,souffle-c")
    p_base.add_argument("--pg", default="127.0.0.1:15499")
    p_base.add_argument("--corpus")
    p_base.add_argument("--stages")
    p_base.add_argument("--rank-by")
    p_base.add_argument("--max-cones", type=int)
    p_base.add_argument("--souffle-c-max", type=int)
    p_base.add_argument("--repeat", type=int, default=3)
    p_base.add_argument("--jobs", type=int, default=6)
    p_base.add_argument("--timeout", type=int)

    p_meas = sub.add_parser("measure", help="Measure an engine binary + shape on a suite")
    p_meas.add_argument("--suite", required=True)
    p_meas.add_argument("--baseline", required=True)
    p_meas.add_argument("--label", required=True)
    p_meas.add_argument("--bin", default=str(REPO_ROOT / "target/profiling/rerail-engine"))
    p_meas.add_argument("--out", required=True)
    p_meas.add_argument("--corpus")
    p_meas.add_argument("--max-files", type=int)
    p_meas.add_argument("--env", action="append", help="Extra env var KEY=VAL (repeatable)")
    p_meas.add_argument("--runs", type=int, default=4)
    p_meas.add_argument("--mode", choices=["edit", "fresh"], default="edit")
    p_meas.add_argument("--notes", default="")
    p_meas.add_argument("--no-profile", action="store_true")
    p_meas.add_argument("--timeout", type=int, default=600)

    p_imp = sub.add_parser("import-legacy", help="Import existing scratchpad SQLite/Postgres baseline + merge Soufflé")
    p_imp.add_argument("--suite", required=True)
    p_imp.add_argument("--src-dir", required=True)
    p_imp.add_argument("--corpus-key", required=True)
    p_imp.add_argument("--out", required=True)
    p_imp.add_argument("--merge-tsv", action="append")
    p_imp.add_argument("--merge-capture", action="append")

    p_ren = sub.add_parser("render", help="Render multi-iteration comparison dashboard")
    p_ren.add_argument("--data-dir", required=True)
    p_ren.add_argument("--out", required=True)

    args = ap.parse_args()
    {
        "suites": cmd_suites,
        "capture": cmd_capture,
        "baseline": cmd_baseline,
        "measure": cmd_measure,
        "import-legacy": cmd_import_legacy,
        "render": cmd_render,
    }[args.cmd](args)


if __name__ == "__main__":
    main()
