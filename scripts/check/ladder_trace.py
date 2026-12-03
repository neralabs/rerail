#!/usr/bin/env python3
"""Ranks where the delta ladder's work goes, from its trace mode's file (RERAIL_LADDER_TRACE; native/crates/delta_exec/
src/ladder/trace.rs; `ladder::tests::trace_sweep` runs every rung under it).

    scripts/check/ladder_trace.py FILE [--top N]

Five reports, each a list of the problem areas it finds, worst first:

1. broken: every broken case, by law.
2. past k: every edit whose work (rows read + probes + rows written + rows walked) is more than C8's k (6) times its
   measure (rows edited + δout + rows touched) for each of the program's atoms, at N, with its rows walked by phase.
3. phases: each operation phase's rows walked against the measure of the edits it ran in: its sum, and its worst edit
   per atom (the case, the program, the edit's measure in its parts).
4. grows: the phases of keyed programs whose (launches, items, rows walked) differ between N and 2N at the same edit:
   the work that grows with the state (C8's doubling).
5. walked twice: an operation's count and write phases that walk the same rows in one edit (the count re-walking what
   the write walks), by operation: their rows and the edits they cost most in.
6. turns: each edit past k (or each `--turns CASE:EDIT`), turn by turn at N, from FILE.turns: the operation and phase,
   its launch's params (a wave's position p, open, mode, group), its items and rows walked.
"""

import argparse
import collections
import csv
import sys

K_PER_ATOM = 6.0
NUMS = ("keyed", "edit", "stage", "atoms", "edited", "d_out", "touched", "read", "probes", "written", "walked", "lsm", "launches", "items", "phase_walked")


def rows(path):
    csv.field_size_limit(sys.maxsize)
    with open(path, newline="") as f:
        for r in csv.DictReader(f, delimiter="\t", quoting=csv.QUOTE_NONE):
            for k in NUMS:
                r[k] = int(r[k]) if r.get(k) not in (None, "") else None
            yield r


def short(s, n=110):
    return s if len(s) <= n else s[: n - 1] + "…"


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("trace")
    ap.add_argument("--top", type=int, default=15)
    ap.add_argument("--turns", action="append", default=[], help="CASE:EDIT, e.g. 'named seed 3:5'")
    ap.add_argument("--program", default="", help="only turns of programs holding this text")
    a = ap.parse_args()

    broken = []
    # (case, size, edit) -> {"atoms", "measure", "parts", "program", "stages": {stage: work}, "phases": {(stage, phase): (launches, items, walked)}}
    edits = {}
    for r in rows(a.trace):
        if r["law"]:
            broken.append(r)
            continue
        key = (r["case"], r["program"], r["size"], r["edit"])
        e = edits.setdefault(key, {"atoms": r["atoms"], "keyed": r["keyed"], "parts": (r["edited"], r["d_out"], r["touched"]), "change": r.get("change") or "", "stages": {}, "phases": {}})
        e["stages"][r["stage"]] = (r["read"], r["probes"], r["written"], r["walked"])
        e["phases"][(r["stage"], r["phase"])] = (r["launches"], r["items"], r["phase_walked"])

    print(f"{len(edits)} edits traced (N and 2N), {len(broken)} cases broken")

    print("\n== 1. broken, by law")
    by_law = collections.defaultdict(list)
    for b in broken:
        by_law[b["law"]].append(b)
    for law, bs in sorted(by_law.items(), key=lambda x: -len(x[1])):
        print(f"{law}: {len(bs)}")
        for b in bs[: a.top]:
            print(f"  {b['case']}: {short(b['program'], 80)}\n    {short(b['what'], 300)}")

    def measure(e):
        return sum(e["parts"])

    def work(e):
        return [sum(w[i] for w in e["stages"].values()) for i in range(4)]

    print(f"\n== 2. past k ({K_PER_ATOM} an atom): work over the measure, at N")
    past = []
    for (case, prog, size, edit), e in edits.items():
        if size != "N" or edit == 0 or not e["keyed"]:
            continue
        w = work(e)
        k = sum(w) / max(measure(e), 1) / e["atoms"]
        if k > K_PER_ATOM:
            past.append((k, case, prog, edit, e, w))
    past.sort(key=lambda x: -x[0])
    print(f"{len(past)} edits")
    for k, case, prog, edit, e, w in past[: a.top]:
        walked = {p: v[2] for (s, p), v in e["phases"].items() if v[2]}
        print(f"  {k:6.2f}  {case} edit {edit}: {short(prog)}")
        print(f"          work (read, probes, written, walked) {tuple(w)} over (edited, δout, touched) {e['parts']}, {e['atoms']} atoms")
        print(f"          walked: {dict(sorted(walked.items(), key=lambda x: -x[1]))}")
        print(f"          change: {short(e['change'], 200)}")

    print("\n== 3. phases: rows walked against the edits' measure (at N, past the first edit)")
    ph = collections.defaultdict(lambda: [0, 0, 0.0, None])
    for (case, prog, size, edit), e in edits.items():
        if size != "N" or edit == 0:
            continue
        m = max(measure(e), 1)
        for (s, p), v in e["phases"].items():
            if not v[2]:
                continue
            t = ph[p]
            t[0] += v[2]
            t[1] += m
            per = v[2] / m / e["atoms"]
            if per > t[2]:
                t[2], t[3] = per, (case, prog, edit, e["parts"], v[2])
    for p, (walked, m, worst, at) in sorted(ph.items(), key=lambda x: -x[1][2])[: a.top]:
        case, prog, edit, parts, v = at
        print(f"  {p}: {walked} walked over measures {m} ({walked / m:.2f}); worst {worst:.2f} an atom: {case} edit {edit}, {v} walked over {parts}: {short(prog, 80)}")

    print("\n== 4. grows: keyed programs' phases that differ between N and 2N")
    grows = collections.defaultdict(list)
    for (case, prog, size, edit), e in edits.items():
        if size != "N" or not e["keyed"] or edit == 0:
            continue
        d = edits.get((case, prog, "2N", edit))
        if d is None:
            continue
        for sp, v in e["phases"].items():
            u = d["phases"].get(sp)
            if u != v:
                grows[sp[1]].append((case, edit, sp[0], v, u, prog))
    for p, gs in sorted(grows.items(), key=lambda x: -len(x[1]))[: a.top]:
        case, edit, s, v, u, prog = gs[0]
        print(f"  {p}: {len(gs)} edits; first {case} edit {edit} stage {s}: (launches, items, walked) {v} at N, {u} at 2N: {short(prog, 80)}")

    print("\n== 5. walked twice: an operation's count and write phases walking the same rows in one edit (at N)")
    twice = collections.defaultdict(lambda: [0, 0, []])
    for (case, prog, size, edit), e in edits.items():
        if size != "N" or edit == 0:
            continue
        for (s, p), v in e["phases"].items():
            op, _, phase = p.rpartition(".")
            if phase != "count" or not v[2]:
                continue
            w = e["phases"].get((s, f"{op}.write"))
            if w and w[2] == v[2]:
                t = twice[op]
                t[0] += v[2]
                t[1] += 1
                t[2].append((v[2] / max(measure(e), 1), case, edit, v[2], e["parts"]))
    for op, (walked, n, at) in sorted(twice.items(), key=lambda x: -x[1][0]):
        at.sort(key=lambda x: -x[0])
        worst = "; ".join(f"{c} edit {ed}: {v} over {parts}" for _, c, ed, v, parts in at[:3])
        print(f"  {op}: {walked} rows walked again by its write, in {n} edits; most per measure: {worst}")

    wanted = [(c, int(e), a.program) for c, _, e in (t.rpartition(":") for t in a.turns)] or [(case, edit, prog) for _, case, prog, edit, _, _ in past[: a.top]]
    print("\n== 6. turns, at N (seq op.phase [p open mode group] items walked)")
    try:
        f = open(a.trace + ".turns", newline="")
    except OSError:
        print("  no turns file")
        return
    by = collections.defaultdict(list)
    with f:
        for r in csv.DictReader(f, delimiter="\t", quoting=csv.QUOTE_NONE):
            for w in wanted:
                if r["size"] == "N" and (r["case"], int(r["edit"])) == w[:2] and w[2] in r["program"]:
                    by[w].append(r)
    for w in wanted:
        print(f"  {w[0]} edit {w[1]}: {short(w[2], 100)}")
        for r in by.get(w, []):
            print(f"    {r['seq']:>4} {r['op']}.{r['phase']:<8} [{r['p']} {r['open']} {r['mode']} {r['group']}] {r['items']:>5} {r['walked']:>5}")


if __name__ == "__main__":
    main()
