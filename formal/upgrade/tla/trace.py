#!/usr/bin/env python3
"""Prints a TLC counterexample (`check.sh` with TLC_TRACE=<file.json>) as the steps taken and what each changed.

    trace.py TRACE.json [--final]

Each step prints TLC's action label and the variables it changed, as `path: before -> after`, one line each; `--final`
also prints the last state's checkouts, homes and the rules each checkout has had (`hadC`), which the property is
about.
"""
import json
import sys


def flatten(value, prefix=""):
    if isinstance(value, dict):
        out = {}
        for key, inner in value.items():
            out.update(flatten(inner, f"{prefix}.{key}" if prefix else key))
        return out
    if isinstance(value, list):
        return {prefix: "{" + ", ".join(sorted(map(str, value))) + "}"}
    return {prefix: json.dumps(value) if isinstance(value, str) else str(value).lower()}


def main() -> None:
    path = sys.argv[1]
    final = "--final" in sys.argv[2:]
    with open(path) as source:
        trace = json.load(source)["counterexample"]
    states = [state for _, state in trace["state"]]
    actions = trace["action"]
    print("init")
    for index, step in enumerate(actions):
        before, info, after = flatten(step[0][1]), step[1], flatten(step[2][1])
        changed = [key for key in after if key != "hadC" and not key.startswith("hadC.") and before.get(key) != after[key]]
        print(f"{index + 1:>2}. {info['name']}")
        for key in changed:
            print(f"      {key}: {before.get(key)} -> {after[key]}")
    if len(states) > len(actions) + 1:
        print("(the trace ends in a loop back to an earlier state)")
    if final:
        last = flatten(states[-1])
        print("final state:")
        for key in sorted(last):
            if key.split(".")[0] in {
                "ver", "ipk", "db", "home", "runtime", "mark", "rec", "hadC",
                "row", "file", "stamp", "phase", "backup", "reported", "edits", "acknowledged", "stale",
            } or key.startswith("wt."):
                print(f"  {key} = {last[key]}")


if __name__ == "__main__":
    main()
