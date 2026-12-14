#!/usr/bin/env python3
"""Refuses an address written where a device reads it (decision 0740, step 7).

A record a device reads names a block by its reference (`descriptor::refer`, descriptor << 32 | offset), which each
launch resolves through its own table of bases: a block can be mapped on the CPU and on several GPUs at once, each at
its own address. The check is a rule of the engine's own, `docs/rule-syntax/packs/engine/engine-device-addresses.rerail`
(its header says what it refuses and how an encoder's word is marked); this runs it over the tree with the engine's
`run-policies`, on the CPU (`RERAIL_GPU=none`), and prints each finding.

It runs only when the commit changes a Rust file of `native/` (the index against HEAD), or always with --all. The
engine is `$RERAIL_ENGINE`, else the checkout's `native/target/debug/rerail-engine` (ROOT, the hook's own checkout
when it checks a throwaway merge); without one the check says so and passes: build the CLI
(`cargo build --bin rerail-engine --features test-hooks`) and run this again.

Usage: check_device_addresses.py [--all] [--root ROOT]
"""
import json
import os
import subprocess
import sys
import tempfile

RULE = "docs/rule-syntax/packs/engine/engine-device-addresses.rerail"


def changed_rust() -> bool:
    out = subprocess.run(["git", "diff", "--cached", "--name-only", "HEAD"], capture_output=True, text=True, check=False)
    return any(p.startswith("native/") and p.endswith(".rs") for p in out.stdout.splitlines())


def main() -> int:
    args = sys.argv[1:]
    root = os.getcwd()
    if "--root" in args:
        root = args[args.index("--root") + 1]
    if "--all" not in args and not changed_rust() and not any(p == RULE for p in staged()):
        return 0
    engine = os.environ.get("RERAIL_ENGINE") or os.path.join(root, "native/target/debug/rerail-engine")
    if not os.access(engine, os.X_OK):
        print(f"check_device_addresses: no engine at {engine}, so no address written where a device reads it is "
              "looked for (decision 0740): build it with `cargo build --bin rerail-engine --features test-hooks`",
              file=sys.stderr)
        return 0
    with tempfile.TemporaryDirectory(prefix="rerail-device-addresses-") as out:
        env = dict(os.environ, RERAIL_GPU="none")
        run = subprocess.run(["nice", "-n", "19", engine, "run-policies", ".", out, RULE], capture_output=True,
                             text=True, env=env, check=False)
    try:
        report = json.loads(run.stdout)
    except json.JSONDecodeError:
        print(f"check_device_addresses: the engine's run-policies failed (exit {run.returncode}):\n{run.stderr}",
              file=sys.stderr)
        return 1
    found = report.get("diagnostics", [])
    if report.get("status") != "completed" and not found:
        print(f"check_device_addresses: the rule's run did not complete ({report.get('status')}):\n{run.stderr}",
              file=sys.stderr)
        return 1
    for d in found:
        print(f"{d['path']}:{d['line']}: {d.get('code', 'DEVICE_ADDRESS_STORED')}: an address written where a device "
              "reads it (decision 0740): write the reference, or mark the encoder's word `// address (0740): <why>`",
              file=sys.stderr)
    return 1 if found else 0


def staged() -> list[str]:
    out = subprocess.run(["git", "diff", "--cached", "--name-only", "HEAD"], capture_output=True, text=True, check=False)
    return out.stdout.splitlines()


if __name__ == "__main__":
    sys.exit(main())
