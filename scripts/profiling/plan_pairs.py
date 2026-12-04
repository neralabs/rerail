#!/usr/bin/env python3
"""Two runs' order plans, paired open by open: the same facts give the same plan (the Class Executor plan, S3).

Each run's log holds the plans `RERAIL_ORDER_PLAN=plan` prints, one line an open:
`order-plan <stratum> <digest> OrderPlan { laid: [...], heads: ... }`. A stratum's opens are paired in sequence (the
cases of `test-rr` run one after another). A pair whose recorded inputs (`laid`) differ differs in its facts: by
symbol ids, which the run's parallel batches give in the order they intern texts (an input named with an inlined
constant's id, or an input laid by a symbol column split into other runs). Each open's by-value reads, as it decided
them before planning (the `order-byvalue` lines after its plan: whether an input's value-keyed index was built, which
needs its symbol ids dense enough, `node_bits_chunk`), are its facts too. A pair whose facts are equal and whose plans
are not is a failure, listed. Exit status 1 when there is one. A plan line another process's output cut (Relax's
background build prints compiler errors and its own messages to the same stream) is counted apart, not compared.

Usage: plan_pairs.py <run A's log> <run B's log> [--show N]
"""

import collections
import re
import sys

LAID = re.compile(r"laid: \[(.*?)\], heads:")
CONSTANT = re.compile(r"= \d+")
CUT = re.compile(r"/\S+\.rs:\d+:\d+: E\d{4}: |relax: ")
BY_VALUE = re.compile(r"^order-byvalue (\S+) (w\d+ s\d+) .* cols (\[[^]]*\]) .*decided (\w+) ")


def plans(path):
    """Each stratum's plans, in the order its opens printed them: the plan, and its open's by-value decisions (printed
    after it; a stratum's opens run one after another)."""
    by = collections.defaultdict(list)
    with open(path, errors="replace") as f:
        for line in f:
            if line.startswith("order-plan "):
                parts = line.rstrip("\n").split(" ", 3)
                if len(parts) == 4:
                    by[parts[1]].append((parts[3], []))
            elif m := BY_VALUE.match(line):
                if by[m.group(1)]:
                    by[m.group(1)][-1][1].append(m.group(2, 3, 4))
    return by


def laid(plan):
    m = LAID.search(plan)
    return m.group(1) if m else ""


def main(argv):
    show = 0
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
        for (x, vx), (y, vy) in zip(xs, ys):
            counts["paired"] += 1
            if x == y:
                counts["equal"] += 1
                continue
            if CUT.search(x) or CUT.search(y):
                counts["a line cut by another process's output"] += 1
                continue
            lx, ly = laid(x), laid(y)
            if lx == ly and vx != vy:
                counts["facts differ: a by-value index (its symbol ids' spread)"] += 1
            elif lx != ly:
                same_names = CONSTANT.sub("= K", lx) == CONSTANT.sub("= K", ly)
                counts["facts differ: a constant in an input's name" if same_names else "facts differ: how an input lies"] += 1
            else:
                counts["FACTS EQUAL, PLANS DIFFER"] += 1
                failed.append((stratum, x, y))
    for what in ("paired", "equal", "facts differ: how an input lies", "facts differ: a constant in an input's name",
                 "facts differ: a by-value index (its symbol ids' spread)",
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
