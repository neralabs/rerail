#!/bin/sh
# Regenerate docs/rule-syntax/packs/python-main/ (main's 537 Python JSON rules as engine .rerail rules) and
# reader-check it.
#
#   ENGINE=<rerail-engine binary> [PACK_RULES=<main's pack rules dir>] [RERAIL_RR_LIB=<engine lib dir>] \
#       docs/rule-syntax/site/regen_main_pack.sh [ids file]
#
# PACK_RULES holds main's <id>.json files (and <id>.rerail, a rule written in .rerail, taken as it is) (default: the pack's pinned copy, packs/python-main/source/rules, main's
# Python pack 0.1.8); RERAIL_RR_LIB defaults to the repo's docs/rule-syntax/lib. The ids file (default: every JSON there) names the rules to
# translate. Each rule goes through the engine's translator (`rerail-engine translate-json`, decision 0175), the same
# one that reads a JSON rule file at run time; nothing is edited by hand. The reader check's verdicts go to
# reader-check.txt ("<status> <id>", and the first line of the error), sorted by id.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
out="$here/../packs/python-main"
: "${PACK_RULES:=$out/source/rules}"
: "${ENGINE:?set ENGINE to the rerail-engine binary}"
: "${RERAIL_RR_LIB:=$here/../lib}"
export RERAIL_RR_LIB
ids=${1:--}

# Old generated files move to a trash dir, so a rule dropped from the id list does not linger; the README stays. (Nothing is deleted: the trash dir is under /tmp.)
trash=$(mktemp -d /tmp/ai-trash.rerail-main-pack.XXXXXX)
find "$out" -maxdepth 1 -name '*.rerail' -exec mv {} "$trash"/ \;
if [ "$ids" = - ]; then
    set -- "$PACK_RULES"/*.json
    written=$(ls "$PACK_RULES"/*.rerail 2>/dev/null || true)
else
    set --
    written=
    for id in $(cat "$ids"); do
        if [ -f "$PACK_RULES/$id.rerail" ]; then written="$written $PACK_RULES/$id.rerail"; else set -- "$@" "$PACK_RULES/$id.json"; fi
    done
fi
nice -n 19 "$ENGINE" translate-json "$@" --out "$out"
# A rule the pack holds as .rerail (its logic said in Datalog, R13 §7b: the eight whose JSON had back-references) is
# the pack's file as it is.
for f in $written; do cp "$f" "$out"/; done

check="$trash/check.json"
ls "$out"/*.rerail | xargs nice -n 19 "$ENGINE" check-rr > "$check" 2>/dev/null || true
python3 - "$check" "$out/reader-check.txt" <<'EOF'
import json, os, sys
rows = json.load(open(sys.argv[1]))
lines = []
for r in rows:
    rid = os.path.basename(r["path"]).removesuffix(".rerail")
    err = (r.get("error") or "").strip().splitlines()
    msg = ""
    if err:
        msg = err[1] if len(err) > 1 and err[0].endswith(":") else err[0]
        msg = msg.replace(os.path.dirname(os.path.abspath(r["path"])) + "/", "")
    lines.append(f"{r['status']} {rid}" + (f"  {msg[:200]}" if msg else ""))
lines.sort(key=lambda l: l.split()[1])
open(sys.argv[2], "w").write("\n".join(lines) + "\n")
ok = sum(1 for r in rows if r["status"] == "reader-passed")
print(f"{len(rows)} checked, {ok} reader-passed, {len(rows) - ok} reader-failed")
EOF
