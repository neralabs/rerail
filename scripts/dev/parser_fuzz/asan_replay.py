#!/usr/bin/env python3
"""Nightly ASan + UBSan corpus replay over all persisted fuzzing corpora and regressions.

Builds `rerail-tests-tape` with AddressSanitizer + overflow checks (and C/C++ ASan/UBSan for
tree-sitter grammars and simdjson) and replays every saved input in `<out>/<target>/corpus/`
and `<out>/<target>/findings/` plus `fuzz_regressions.jsonl`.
"""

import argparse
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

from .build import ROOT, TEST, nice


def build_asan_binary():
    """Build the libFuzzer-compatible test binary with AddressSanitizer + overflow checks."""
    rustflags = [
        "--cfg=rerail_libfuzzer",
        "-Zsanitizer=address",
        "-Coverflow-checks=on",
        "-Cforce-frame-pointers=yes",
    ]
    env = dict(
        os.environ,
        RUSTC_BOOTSTRAP="1",
        CFLAGS="-fsanitize=address,undefined -fno-omit-frame-pointer -O1 -g",
        CXXFLAGS="-fsanitize=address,undefined -fno-omit-frame-pointer -O1 -g",
        ASAN_OPTIONS="detect_leaks=0:abort_on_error=1",
        UBSAN_OPTIONS="print_stacktrace=1:halt_on_error=1",
    )
    command = [
        "nice",
        "-n",
        "19",
        "cargo",
        "-Z",
        "profile-rustflags",
        "--config",
        "profile.test.rustflags=" + json.dumps(rustflags),
        "test",
        "--locked",
        "--no-run",
        "-p",
        "rerail-tests-tape",
        "--lib",
        "--features",
        "test-hooks",
        "--message-format=json-render-diagnostics",
    ]
    exe = None
    with subprocess.Popen(command, cwd=ROOT / "native", env=env, stdout=subprocess.PIPE, text=True) as proc:
        for line in proc.stdout:
            if not line.startswith("{"):
                continue
            event = json.loads(line)
            if event.get("executable") and event.get("target", {}).get("name") == "rerail_tests_tape":
                exe = Path(event["executable"])
        if proc.wait() or not exe:
            raise SystemExit("Could not build the ASan/UBSan parser test binary.")
    return exe


def collect_target_inputs(out: Path, dialects=None):
    selected = set(dialects) if dialects else None
    per_target = {}
    for target_dir in sorted(p for p in out.iterdir() if p.is_dir()):
        target = target_dir.name
        if target.startswith("reader-") or (selected and target not in selected):
            continue
        files = []
        for sub in ("corpus", "seeds", "findings"):
            sub_dir = target_dir / sub
            if not sub_dir.is_dir():
                continue
            for p in sorted(sub_dir.rglob("*")):
                if not p.is_file() or p.name.startswith(".") or p.suffix in (".diagnostic", ".json", ".log"):
                    continue
                files.append(p)
        if files:
            per_target[target] = files
    return per_target


def replay_all(out: Path, *, dialects=None, dry_run=False):
    per_target = collect_target_inputs(out, dialects=dialects)
    total_files = sum(len(v) for v in per_target.values())
    if dry_run:
        print(json.dumps({k: len(v) for k, v in per_target.items()}, indent=2))
        print(f"Dry run: {total_files} inputs across {len(per_target)} targets.")
        return 0
    exe = build_asan_binary()
    asan_env = dict(
        os.environ,
        ASAN_OPTIONS="detect_leaks=0:abort_on_error=1",
        UBSAN_OPTIONS="print_stacktrace=1:halt_on_error=1",
        RERAIL_TEST_TIMEOUT="0",
    )
    # First run all checked-in TDD regressions and scaling/budget tests under ASan+UBSan.
    print("Running fuzz_regressions suite under ASan + UBSan...", flush=True)
    nice(
        str(exe),
        "code_rule_dsl::tape::corpus_parity::generated::fuzz_regressions::",
        "--nocapture",
        env=asan_env,
    )
    failures = []
    with tempfile.TemporaryDirectory(prefix="rerail-asan-replay-") as tmp:
        for target, files in per_target.items():
            print(f"Replaying {len(files)} inputs for {target} under ASan + UBSan...", flush=True)
            findings_dir = Path(tmp) / target
            findings_dir.mkdir(parents=True, exist_ok=True)
            # Pass corpus/seeds directories directly to libFuzzer with -runs=0 (replay only).
            dirs = [str(out / target / sub) for sub in ("corpus", "seeds") if (out / target / sub).is_dir()]
            args = ["fuzz-parsers", "-runs=0", "-timeout=10", *dirs]
            env = dict(
                asan_env,
                RERAIL_FUZZ_DIALECT=target,
                RERAIL_FUZZ_FINDINGS=str(findings_dir),
                RERAIL_LIBFUZZER_ARGS=json.dumps(args),
                RERAIL_FUZZ_TREE_TIER="4",
            )
            res = subprocess.run(
                ["nice", "-n", "19", str(exe), "--exact", TEST, "--ignored", "--nocapture"],
                env=env,
                cwd=tmp,
            )
            if res.returncode != 0:
                failures.append((target, res.returncode))
    if failures:
        print(f"ASan/UBSan replay failed on {len(failures)} target(s): {failures}", file=sys.stderr)
        return 1
    print(f"ASan/UBSan replay passed ({total_files} inputs across {len(per_target)} targets).")
    return 0


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, required=True, help="campaign directory to replay")
    parser.add_argument("--dialect", action="append", help="replay only selected target(s)")
    parser.add_argument("--dry-run", action="store_true", help="list input counts without building")
    args = parser.parse_args()
    return replay_all(args.out.resolve(), dialects=args.dialect, dry_run=args.dry_run)


if __name__ == "__main__":
    raise SystemExit(main())
