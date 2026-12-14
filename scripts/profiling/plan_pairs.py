#!/usr/bin/env python3
"""Two runs' order plans, paired open by open: the same facts give the same plan (the Class Executor plan, S3).

Each run's log holds the plans `RERAIL_ORDER_PLAN=plan` prints, one line an open:
`order-plan <stratum> <digest> OrderPlan { laid: [...], heads: ... }`. A stratum's opens are paired in sequence (the
cases of `test-rr` run one after another). A pair whose recorded inputs (`laid`) differ differs in its facts: by
symbol ids, which the run's parallel batches give in the order they intern texts (an input named with an inlined
constant's id, or an input laid by a symbol column split into other runs). Each open's by-value reads, as it decided
them before planning (the `order-byvalue` lines after its plan: whether an input's value-keyed index was built, which
needs its symbol ids dense enough, `node_bits_chunk`), are its facts too, and so are its probes (`order-probes`: which of the component's lines are joins, its writers). A
pair whose facts are equal and whose plans
are not is a failure, listed. Exit status 1 when there is one. A plan line another process's output cut (Relax's
background build prints compiler errors and its own messages to the same stream) is counted apart, not compared.

A field one run's plans hold and the other's do not (a field a move adds) is set aside in both with `--set-aside
<field>` (a writer's `layouts`, S4c's).

Usage: plan_pairs.py <run A's log> <run B's log> [--show N] [--set-aside FIELD]...
"""

import collections
import re
import sys

LAID = re.compile(r"laid: \[(.*?)\], heads:")
CONSTANT = re.compile(r"= \d+")
CUT = re.compile(r"/\S+\.rs:\d+:\d+: E\d{4}: |relax: ")
# The earlier chunks' record each derived input's keyed read is planned from (`order-record`): which chunks were filed
# before an open is a fact of the run, as a by-value index's is.
RECORD = re.compile(r"^order-record (\S+) (w\d+ s\d+) (.*)$")
# The component's probes as its lines made them at the open (`order-probes`): its writers are its joins, and which
# lines its planner made joins (a line unplanned or SQL at the open, a whole join made) is a fact of the run.
PROBES = re.compile(r"^order-probes (\S+) (.*)$")
# A record's own facts (`InRel::read_facts`): its key's distinct values, as its statistics gave them when the open read
# them, whether its rows lie in an order the key leads, and whether a producer wrote it.
DISTINCT = re.compile(r" distinct \S+")
# Whether its block hash index was built when the plan was made (`plan_at::block_hash_found`, the read it plans
# first): another component's first probe may build it at any time, a fact of the run's timing.
BUILT = re.compile(r" built \w+")
BY_VALUE = re.compile(r"^order-byvalue (\S+) (w\d+ s\d+) .* cols (\[[^]]*\]) .*decided (\w+) ")


def plans(path):
    """Each stratum's plans, in the order its opens printed them: the plan, its open's by-value decisions, the records
    its reads were planned from and its probes (printed after it; a stratum's opens run one after another). A log from
    before `order-probes` holds no probes (`None`)."""
    by = collections.defaultdict(list)
    with open(path, errors="replace") as f:
        for line in f:
            if line.startswith("order-plan "):
                parts = line.rstrip("\n").split(" ", 3)
                if len(parts) == 4:
                    by[parts[1]].append([parts[3], [], [], None])
            elif m := BY_VALUE.match(line):
                if by[m.group(1)]:
                    by[m.group(1)][-1][1].append(m.group(2, 3, 4))
            elif m := PROBES.match(line):
                if by[m.group(1)]:
                    by[m.group(1)][-1][3] = m.group(2)
            elif m := RECORD.match(line):
                if by[m.group(1)]:
                    by[m.group(1)][-1][2].append(m.group(2, 3))
    return by


def set_aside(plan, field):
    """`plan` without each `, <field>: [...]` (its brackets matched, quoted text skipped)."""
    out, at, key = [], 0, f", {field}: ["
    while (start := plan.find(key, at)) >= 0:
        out.append(plan[at:start])
        i, depth, quoted = start + len(key), 1, False
        while i < len(plan) and depth:
            ch = plan[i]
            if quoted:
                quoted = ch != '"' or plan[i - 1] == "\\"
            elif ch == '"':
                quoted = True
            elif ch == "[":
                depth += 1
            elif ch == "]":
                depth -= 1
            i += 1
        at = i
    out.append(plan[at:])
    return "".join(out)


def laid(plan):
    m = LAID.search(plan)
    return m.group(1) if m else ""


def main(argv):
    show = 0
    aside = []
    while "--set-aside" in argv:
        at = argv.index("--set-aside")
        aside.append(argv[at + 1])
        argv = argv[:at] + argv[at + 2:]
    if "--show" in argv:
        at = argv.index("--show")
        show = int(argv[at + 1])
        argv = argv[:at] + argv[at + 2:]
    if len(argv) != 3:
        sys.exit(__doc__)
    a, b = plans(argv[1]), plans(argv[2])
    counts = collections.Counter()
    failed = []
    for stratum, xs in a.items():
        ys = b.get(stratum, [])
        if len(xs) != len(ys):
            counts["not paired (a stratum named or opened otherwise)"] += len(xs)
            continue
        for (x, vx, rx, px), (y, vy, ry, py) in zip(xs, ys):
            # Asked of the lines as written: a field set aside may hold the cut, and setting it aside, the rest.
            cut = CUT.search(x) or CUT.search(y)
            for field in aside:
                x, y = set_aside(x, field), set_aside(y, field)
            counts["paired"] += 1
            if x == y:
                counts["equal"] += 1
                continue
            if cut:
                counts["a line cut by another process's output"] += 1
                continue
            lx, ly = laid(x), laid(y)
            if lx == ly and vx != vy:
                counts["facts differ: a by-value index (its symbol ids' spread)"] += 1
            elif lx != ly:
                same_names = CONSTANT.sub("= K", lx) == CONSTANT.sub("= K", ly)
                counts["facts differ: a constant in an input's name" if same_names else "facts differ: how an input lies"] += 1
            else:
                if px is not None and py is not None and px != py:
                    counts["facts differ: the component's probes (which lines are joins)"] += 1
                    continue
                if rx != ry:
                    # Its key's distinct values (`distinct`, its statistics') or the rest of its record.
                    unbuilt = lambda r: [(at, BUILT.sub("", t)) for at, t in r]
                    seen = lambda r: [(at, DISTINCT.sub("", t)) for at, t in unbuilt(r)]
                    if unbuilt(rx) == unbuilt(ry):
                        counts["facts differ: a block hash index built (another component's probe)"] += 1
                    elif seen(rx) == seen(ry):
                        counts["facts differ: a key's distinct values (its statistics)"] += 1
                    else:
                        counts["facts differ: the earlier chunks' record of a read"] += 1
                    continue
                counts["FACTS EQUAL, PLANS DIFFER"] += 1
                failed.append((stratum, x, y))
    for what in ("paired", "equal", "facts differ: how an input lies", "facts differ: a constant in an input's name",
                 "facts differ: a by-value index (its symbol ids' spread)", "facts differ: the earlier chunks' record of a read",
                 "facts differ: a key's distinct values (its statistics)",
                 "facts differ: a block hash index built (another component's probe)",
                 "facts differ: the component's probes (which lines are joins)",
                 "not paired (a stratum named or opened otherwise)", "a line cut by another process's output",
                 "FACTS EQUAL, PLANS DIFFER"):
        print(f"{counts[what]:8} {what}")
    for stratum, x, y in failed[:show]:
        print(f"== {stratum}")
        parts = re.compile(r"(?=WriterPlan|ReadPlan|heads:|reads:|writes:)")
        for p, q in zip(parts.split(x), parts.split(y)):
            if p != q:
                print(f"  A {p[:400]}\n  B {q[:400]}")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
