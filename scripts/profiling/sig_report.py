#!/usr/bin/env python3
"""Counts a run's `sig-report` lines (`RERAIL_SIG_REPORT=1`, the Class Executor plan S4c-r1's report): each class
part's form at the run, as today's layouts lie, against its step's planned form, once a rule's step. Information, not
a gate: read to tell an improvement from a porting bug.

    sig_report.py RUN.log [--show N]

Also counts its `compile-report` lines (`RERAIL_COMPILE_REPORT=1`, S4d2's report): each spec's compile over the run
against setfix's, by kind; and its `analyse-report` lines (S4d3's): each spec's analyses over the run against
setfix's, the specs that differ counted by analysis (a spec may differ in several); and its `chain-report` lines
(S4d4's): each spec's chain over the run against setfix's, the same, a view's part alone (its kind as a plain one's),
or differing, by what differs first; and its `read-report` lines (S4d5a's): each keyed read of an input at a
component's open, setfix's listing against the run's, the reads that differ counted by setfix's path, its listing and
the run's form and listing (a lying that differs alone is counted as such, by path and form; its line shows both
sides' runs); and its `order-report` lines (S4d5b's): each component's order plan over the run against setfix's, the
components that differ counted by field (a writer's fields by name: steps, arrives, emit, layouts).

Prints the steps that agree, by form; those that differ, by (today's -> planned); those the plan leaves unfit, by
why; and with --show, up to N rules of each difference.
"""
import argparse
import collections
import re

COMPILE = re.compile(r"^compile-report (.*?) :: (.*)$")
ANALYSE = re.compile(r"^analyse-report (same|differs ([^:]*?)) :: (.*)$")
READ = re.compile(r"^read-report (same|differs) (\S+) w\d+ s\d+ (\S+) cols (\[.*?\]) then (\S+) :: setfix (.*?) lies (\d+)/(\d+) path (\d+) / run (.*)$")
ORDER = re.compile(r"^order-report (same|differs|none) (\S+)(?: :: (.*))?$")
CHAIN = re.compile(r"^chain-report (same|view|differs) ?(.*?) :: (.*)$")
LINE = re.compile(r"^sig-report (same|differs) (\S+)(?: -> (unfit \((.*)\)|\S+))? step (\d+) (\S+) :: (.*)$")


def chain_kind(kind, detail):
    """A chain report's class: `same`, `view`, or what differs first (a refusal and why, a part's kinds, the rest)."""
    if kind != "differs":
        return kind
    at = r"(?:Some\(\d+\)|None)"
    if m := re.match(rf"refused@{at}\((.*?)\)/chained", detail):
        return f"setfix refused, the run chained: {m.group(1)}"
    if m := re.match(rf"chained/refused@{at}\((.*)\)", detail):
        return f"setfix chained, the run refused: {m.group(1)}"
    if m := re.match(rf"refused@{at}\((.*?)\)/refused@{at}\((.*)\)", detail):
        return f"both refused: {m.group(1)} / {m.group(2)}"
    if m := re.match(r"part@\d+=(\w+|-)[^/]*/(\w+|-)", detail):
        return f"part {m.group(1)}/{m.group(2)}" if m.group(1) != m.group(2) else f"part {m.group(1)}'s steps, program or text"
    return "rest (whole, cut, made, joined or negated texts)"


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
    reads = collections.Counter()
    read_specs = collections.defaultdict(list)
    chained = collections.Counter()
    chained_specs = collections.defaultdict(list)
    ordered = collections.Counter()
    ordered_comps = collections.defaultdict(list)
    for line in open(a.log, errors="replace"):
        if m := ORDER.match(line.rstrip("\n")):
            kind, comp, detail = m.groups()
            # Each differing field by name (a writer's without its number or step).
            fields = sorted({re.sub(r"^w\d+:", "", re.sub(r"@\d+", "", f.split("=", 1)[0])) for f in re.findall(r"(?:^| )((?:w\d+:)?\w+(?:@\d+)?=)", detail or "")}) if kind == "differs" else [kind]
            for f in fields:
                ordered[f] += 1
                ordered_comps[f].append(f"{comp} :: {detail or ''}")
            continue
        if m := READ.match(line.rstrip("\n")):
            agree, comp, rel, cols, then, theirs, truns, tlen, path, run = m.groups()
            if agree == "same":
                key = "same"
            else:
                form, _, rest = run.partition(" ")
                listing = rest.rsplit(" lies ", 1)[0]
                key = f"path {path} setfix {theirs.split(' ')[0].split('{')[0]} / run {form} {listing.split(' ')[0].split('{')[0]}"
                if listing == theirs:
                    key = f"lying only: path {path} {theirs.split(' ')[0].split('{')[0]} / run {form}"
            reads[key] += 1
            read_specs[key].append(f"{rel} cols {cols} then {then} :: setfix {theirs} / run {run}")
            continue
        if m := CHAIN.match(line.rstrip("\n")):
            k = chain_kind(m.group(1), m.group(2))
            chained[k] += 1
            chained_specs[k].append(f"{m.group(2)} :: {m.group(3)}")
            continue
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

    if reads:
        print(f"\n{sum(reads.values())} keyed reads at the opens, setfix's listing against the run's:")
        for kind, n in reads.most_common():
            print(f"  {n:6} {kind}")
            for spec in read_specs[kind][: a.show]:
                print(f"           {spec[:300]}")

    if ordered:
        print("\ncomponents' order plans over the run, against setfix's (by field; a component may differ in several):")
        for kind, n in ordered.most_common():
            print(f"  {n:6} {kind}")
            for c in ordered_comps[kind][: a.show]:
                print(f"           {c[:400]}")

    if chained:
        print(f"\n{sum(chained.values())} specs chained over the run, against setfix's:")
        for kind, n in chained.most_common():
            print(f"  {n:6} {kind}")
            for spec in chained_specs[kind][: a.show]:
                print(f"           {spec[:300]}")


if __name__ == "__main__":
    main()
