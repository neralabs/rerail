#!/usr/bin/env python3
"""The new engine's coding rules, run by the old engine (docs/rule-syntax/packs/rerail-engine/).

Each rule is a `.rerail` policy over the Rust of decision 0736's crates (blocks, delta_core, delta_exec,
delta_device, delta_twins): the requirements AGENTS.md, the decisions and the user's rules set for that code, as
syntax the rule engine reads. This script runs them with the old engine's `rerail-engine`:

1. no rule reads a comment, but `engine-no-opt-out-marks`, which makes every mark a finding: a rule names code by
   what it is, so no comment can excuse a line, however it is worded (the user, 2026-12-01);
2. `test-rr` on every rule: each rule's own tests (`.test` ... `.end`), its caught and passing cases;
3. `run-policies` over this checkout: every finding, by rule.

A rule in Steer mode holds on the tree today, and a finding of one fails the check (exit 1). A rule in Log mode
names code that still breaks it: its findings are counted, and listed with --list. Run from anywhere in the
checkout:

    python3 scripts/check/check_engine_rules.py [--list] [RULE...]

The engine is `$RERAIL_ENGINE`, else the checkout's `target/debug/rerail-engine` (`cargo build --bin
rerail-engine --features test-hooks`, or a farm build fetched with `scripts/dev/test-remote --fetch
debug/rerail-engine -- …`). It runs at nice 19, each rule in a run of its own, in about 15 seconds.
"""
import collections
import json
import os
import pathlib
import re
import shutil
import subprocess
import sys
import tempfile

ROOT = pathlib.Path(__file__).resolve().parents[2]
RULES = ROOT / "docs/rule-syntax/packs/rerail-engine"


def engine() -> str:
    path = os.environ.get("RERAIL_ENGINE") or str(ROOT / "target/debug/rerail-engine")
    if not os.access(path, os.X_OK):
        sys.exit(f"check_engine_rules: no engine at {path}: build it (cargo build --bin rerail-engine --features "
                 "test-hooks) or name one with RERAIL_ENGINE")
    return path


def run(args: list) -> subprocess.CompletedProcess:
    # The engine reads core's library from this checkout (the rules' own library is here), whichever tree built it.
    env = {**os.environ, "RERAIL_SOURCE_ROOT": str(ROOT)}
    return subprocess.run(["nice", "-n", "19", engine(), *args], cwd=ROOT, env=env, capture_output=True, text=True)


def mode(path: pathlib.Path) -> str:
    m = re.search(r"^\.mode\s+(\w+)", path.read_text(), re.M)
    return m.group(1) if m else "log"


# What a rule would read a comment by: a comment node taken (not skipped: `!kind(a, "line_comment")` leaves one out of a
# call's arguments), or a relation built on one.
READS_COMMENTS = re.compile(r'(?<!!)\bkind\(\s*\w+\s*,\s*"(?:line_comment|block_comment|doc_comment)"|\b(?:marked_by|mark_line|engine_mark)\b')
MARKS_RULE = "engine-no-opt-out-marks"


def reads_comments(path: pathlib.Path) -> list:
    """The lines of a rule (or of the rules' library) that read a comment: its clauses, not its tests or its comments."""
    lines, found, in_test = path.read_text().splitlines(), [], False
    for n, line in enumerate(lines, 1):
        if line.startswith(".test"):
            in_test = True
        if not in_test and not line.lstrip().startswith("//") and READS_COMMENTS.search(line):
            found.append(f"{path.relative_to(ROOT) if path.is_relative_to(ROOT) else path}:{n}: {line.strip()[:100]}")
        if line.startswith(".end"):
            in_test = False
    return found


def main() -> int:
    listing = "--list" in sys.argv
    names = [a for a in sys.argv[1:] if not a.startswith("--")]
    rules = sorted(p for p in RULES.glob("engine-*.rerail") if not names or p.stem in names)
    if not rules:
        sys.exit(f"check_engine_rules: no rule {names} in {RULES.relative_to(ROOT)}")
    failed = 0
    lib = ROOT / "docs/rule-syntax/lib/rust/rerail-engine.rerail"
    readers = [x for p in [lib, *sorted(RULES.glob("engine-*.rerail"))] if p.stem != MARKS_RULE for x in reads_comments(p)]
    if readers:
        print("check_engine_rules: a rule reads a comment (a mark would excuse code): name the code by what it is")
        for x in readers:
            print("    " + x)
        failed = 1
    tests = run(["test-rr", *map(str, rules)])
    for line in tests.stdout.splitlines():
        if line.startswith("FAIL") or line.startswith("    "):
            print(line)
    if tests.returncode != 0:
        print(f"check_engine_rules: the rules' own tests failed\n{tests.stderr.strip()}")
        failed = 1
    # Each rule in a run of its own: run together, every rule is evaluated over the union of their scopes, and
    # `engine-no-opt-out-marks`' (all of native/'s Rust) makes the others' minutes instead of a second each.
    by_rule = collections.defaultdict(list)
    for rule in rules:
        out = pathlib.Path(tempfile.mkdtemp(prefix="rerail-engine-rules-"))
        try:
            found = run(["run-policies", ".", str(out), str(rule)])
        finally:
            shutil.rmtree(out, ignore_errors=True)
        if found.returncode != 0:
            print(f"check_engine_rules: run-policies failed on {rule.stem}\n{found.stderr.strip()}")
            return 1
        for d in json.loads(found.stdout)["diagnostics"]:
            by_rule[d["policy"]].append(d)
    for rule in rules:
        hits = sorted(by_rule.get(rule.stem, []), key=lambda d: (d["path"], d["line"]))
        steer = mode(rule) == "steer"
        print(f"{rule.stem} ({'steer' if steer else 'log'}): {len(hits)}")
        if hits and (steer or listing):
            for d in hits:
                print(f"    {d['path']}:{d['line']}: {d['code']}")
        if hits and steer:
            failed = 1
    return failed


if __name__ == "__main__":
    sys.exit(main())
