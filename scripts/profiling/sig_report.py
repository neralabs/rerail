#!/usr/bin/env python3
"""Counts a run's `sig-report` lines (`RERAIL_SIG_REPORT=1`, the Class Executor plan S4c-r1's report): each class
part's form at the run, as today's layouts lie, against its step's planned form, once a rule's step. Information, not
a gate: read to tell an improvement from a porting bug.

    sig_report.py RUN.log [--show N]

Also counts its `compile-report` lines (`RERAIL_COMPILE_REPORT=1`, S4d2's report): each spec's compile over the run
against setfix's, by kind; and its `analyse-report` lines (S4d3's): each spec's analyses over the run against
setfix's, the specs that differ counted by analysis (a spec may differ in several).

Prints the steps that agree, by form; those that differ, by (today's -> planned); those the plan leaves unfit, by
why; and with --show, up to N rules of each difference.
"""
import argparse
import collections
import re

COMPILE = re.compile(r"^compile-report (.*?) :: (.*)$")
ANALYSE = re.compile(r"^analyse-report (same|differs ([^:]*?)) :: (.*)$")
LINE = re.compile(r"^sig-report (same|differs) (\S+)(?: -> (unfit \((.*)\)|\S+))? step (\d+) (\S+) :: (.*)$")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("log")
    ap.add_argument("--show", type=int, default=0)
    a = ap.parse_args()
    same = collections.Counter()
    differs = collections.Counter()
    unfit = collections.Counter()
    rules = collections.defaultdict(list)
    compiled = collections.Counter()
    compiled_specs = collections.defaultdict(list)
    analysed = collections.Counter()
    analysed_specs = collections.defaultdict(list)
    analyses = 0
    for line in open(a.log, errors="replace"):
        if m := ANALYSE.match(line.rstrip("\n")):
            analyses += 1
            # Each analysis that differs: `<name>@<step>`, `one` and `ordered` with each side's answer and why after it.
            names = re.findall(r"(?:^| )((?:steps|ranges|ordered|probes|one|lookups)(?=@\d)|multi(?= |$))", m.group(2) or "") or ["same"]
            for name in names:
                analysed[name] += 1
                detail = re.search(rf"(?:^| )({name}(?:@\d.*?)?)(?= (?:(?:steps|ranges|ordered|probes|one|lookups)@\d|multi(?: |$))|$)", m.group(2) or "")
                analysed_specs[name].append(f"{detail.group(1) if detail else name} :: {m.group(3)}")
            continue
        if c := COMPILE.match(line.rstrip("\n")):
            compiled[c.group(1)] += 1
            compiled_specs[c.group(1)].append(c.group(2))
            continue
        m = LINE.match(line.rstrip("\n"))
        if not m:
            continue
        kind, site, planned, why, step, part, spec = m.groups()
        if kind == "same":
            same[(part, site)] += 1
            continue
        key = (part, site, why) if why is not None else (part, site, planned)
        (unfit if why is not None else differs)[key] += 1
        rules[(why is not None,) + key].append(f"step {step} :: {spec}")
    total = sum(same.values()) + sum(differs.values()) + sum(unfit.values())
    print(f"{total} class parts' steps: {sum(same.values())} the same, {sum(differs.values())} another planned form, {sum(unfit.values())} unfit as planned")
    print("\nthe same:")
    for (part, f), n in same.most_common():
        print(f"  {n:6} {part}<{f}>")
    print("\nanother planned form (today's -> planned):")
    for (part, f, p), n in differs.most_common():
        print(f"  {n:6} {part}<{f}> -> {part}<{p}>")
        for r in rules[(False, part, f, p)][: a.show]:
            print(f"           {r[:200]}")
    print("\nunfit as planned (today's form, why):")
    for (part, f, why), n in unfit.most_common():
        print(f"  {n:6} {part}<{f}>: {why}")
        for r in rules[(True, part, f, why)][: a.show]:
            print(f"           {r[:200]}")

    if compiled:
        print(f"\n{sum(compiled.values())} specs compiled over the run, against setfix's:")
        for kind, n in compiled.most_common():
            print(f"  {n:6} {kind}")
            for spec in compiled_specs[kind][: a.show]:
                print(f"           {spec[:200]}")

    if analyses:
        print(f"\n{analyses} specs analysed over the run, against setfix's ({analysed['same']} the same); differing, by analysis:")
        for name, n in analysed.most_common():
            if name == "same":
                continue
            print(f"  {n:6} {name}")
            for spec in analysed_specs[name][: a.show]:
                print(f"           {spec[:200]}")


if __name__ == "__main__":
    main()
