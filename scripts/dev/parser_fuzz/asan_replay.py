#!/usr/bin/env python3
"""Nightly ASan + UBSan + overflow-checks corpus replay across persisted fuzzing corpora.

Builds `rerail-tests-tape` with `-Z sanitizer=address` + `-C overflow-checks=on` (and C/C++
`-fsanitize=address,undefined -fsanitize-trap=undefined` for tree-sitter grammars and simdjson)
using an explicit `--target <host>` so proc-macros and build scripts compile cleanly without ASan.
Runs all checked-in TDD regressions, adversarial scaling, budget/control-byte, and wide-line tests,
then replays every persisted corpus, seed, and finding input via `replay_corpus_dir`.
"""

import argparse
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import zipfile

from .build import ROOT, nice

REGRESSIONS_PREFIX = "code_rule_dsl::tape::corpus_parity::generated::fuzz_regressions::"
REPLAY_TEST = REGRESSIONS_PREFIX + "replay_corpus_dir"


def host_triple() -> str:
    for line in subprocess.check_output(["rustc", "-vV"], text=True).splitlines():
        if line.startswith("host: "):
            return line[6:].strip()
    raise SystemExit("Could not determine rustc host triple.")


def build_asan_binary():
    """Build `rerail-tests-tape` for the host target with ASan, UBSan (C/C++), and overflow checks."""
    host = host_triple()
    rustflags = [
        "-Zsanitizer=address",
        "-Coverflow-checks=on",
        "-Cforce-frame-pointers=yes",
    ]
    if sys.platform.startswith("linux"):
        sysroot = Path(subprocess.check_output(["rustc", "--print", "sysroot"], text=True).strip())
        lld = sysroot / "lib" / "rustlib" / host / "bin" / "gcc-ld"
        if lld.is_dir():
            rustflags.extend(["-Clink-arg=-B" + str(lld), "-Clink-arg=-fuse-ld=lld"])
    c_flags = "-fsanitize=address,undefined -fsanitize-trap=undefined -fno-omit-frame-pointer -O1 -g"
    env = dict(
        os.environ,
        RUSTC_BOOTSTRAP="1",
        RERAIL_FARM_ANY_ENV="1",
        CFLAGS=c_flags,
        CXXFLAGS=c_flags,
        ASAN_OPTIONS="detect_leaks=0:abort_on_error=1",
    )
    target_key = f"target.{host}.rustflags"
    command = [
        "nice",
        "-n",
        "19",
        "cargo",
        "test",
        "--locked",
        "--no-run",
        "--target",
        host,
        "--config",
        f"{target_key}={json.dumps(rustflags)}",
        "-p",
        "rerail-tests-tape",
        "--lib",
        "--features",
        "test-hooks,system-allocator",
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


def pack_corpus_zip(out: Path, dest_zip: Path, *, dialects=None) -> tuple[int, int]:
    per_target = collect_target_inputs(out, dialects=dialects)
    count = 0
    with zipfile.ZipFile(dest_zip, "w", compression=zipfile.ZIP_DEFLATED, compresslevel=1) as z:
        for target, files in per_target.items():
            for p in files:
                rel = p.relative_to(out).as_posix()
                z.write(p, rel)
                count += 1
    return len(per_target), count


def run_on_farm(out: Path, *, dialects=None, arch="arm64"):
    staging = ROOT / "tmp"
    staging.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(dir=staging, prefix="asan-replay-") as tmp:
        zip_path = Path(tmp) / "corpus.zip"
        targets, files = pack_corpus_zip(out, zip_path, dialects=dialects)
        mb = zip_path.stat().st_size / (1024 * 1024)
        print(f"Packed {files} inputs across {targets} targets ({mb:.1f} MiB) for farm ASan+UBSan replay.", flush=True)
        rel_dir = Path(tmp).relative_to(ROOT).as_posix()
        rel_zip = zip_path.relative_to(ROOT).as_posix()
        remote_cmd = [
            "nice",
            "-n",
            "19",
            "env",
            "PYTHONPATH=scripts/dev",
            "python3",
            "-m",
            "parser_fuzz.asan_replay",
            "--zip",
            rel_zip,
        ]
        for d in dialects or ():
            remote_cmd.extend(["--dialect", d])
        cmd = [
            "nice",
            "-n",
            "19",
            "scripts/dev/test-remote",
            "--remote-only",
            "--os",
            "linux",
            "--arch",
            arch,
            "--memory",
            "16",
            "--tree",
            "native/grammars/tree-sitter-sql/src",
            "--tree",
            rel_dir,
            "--dir",
            ".",
            "--",
            *remote_cmd,
        ]
        return subprocess.run(cmd, cwd=ROOT).returncode


def replay_root(root: Path, *, dialects=None):
    exe = build_asan_binary()
    asan_env = dict(
        os.environ,
        ASAN_OPTIONS="detect_leaks=0:abort_on_error=1:malloc_context_size=5",
        RERAIL_TEST_TIMEOUT="0",
        RERAIL_REGRESSION_MAX_MS="30000",
    )
    print("Running fuzz_regressions, adversarial scaling, budget/control-byte, and wide-line suites under ASan + UBSan...", flush=True)
    nice(str(exe), REGRESSIONS_PREFIX, "--nocapture", env=asan_env)

    print(f"Replaying persisted corpus under ASan + UBSan from {root}...", flush=True)
    replay_env = dict(asan_env, RERAIL_REPLAY_ROOT=str(root))
    if dialects:
        replay_env["RERAIL_REPLAY_DIALECTS"] = ",".join(dialects)
    nice(str(exe), "--exact", REPLAY_TEST, "--ignored", "--nocapture", env=replay_env)
    return 0


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    src = parser.add_mutually_exclusive_group(required=True)
    src.add_argument("--out", type=Path, help="campaign directory to replay")
    src.add_argument("--zip", type=Path, help="pre-packed corpus zip (used by --farm)")
    parser.add_argument("--dialect", action="append", help="replay only selected target(s)")
    parser.add_argument("--farm", action="store_true", help="package corpus and run on a Linux farm host")
    parser.add_argument("--farm-arch", choices=("arm64", "x86_64"), default="arm64", help="farm CPU architecture")
    parser.add_argument("--dry-run", action="store_true", help="list input counts without building")
    args = parser.parse_args()
    if args.dry_run:
        if not args.out:
            parser.error("--dry-run requires --out")
        per_target = collect_target_inputs(args.out.resolve(), dialects=args.dialect)
        total = sum(len(v) for v in per_target.values())
        print(json.dumps({k: len(v) for k, v in per_target.items()}, indent=2))
        print(f"Dry run: {total} inputs across {len(per_target)} targets.")
        return 0
    if args.farm:
        if not args.out:
            parser.error("--farm requires --out")
        return run_on_farm(args.out.resolve(), dialects=args.dialect, arch=args.farm_arch)
    if args.zip:
        with tempfile.TemporaryDirectory(prefix="rerail-asan-corpus-") as tmp:
            with zipfile.ZipFile(args.zip) as z:
                z.extractall(tmp)
            return replay_root(Path(tmp), dialects=args.dialect)
    return replay_root(args.out.resolve(), dialects=args.dialect)


if __name__ == "__main__":
    raise SystemExit(main())
