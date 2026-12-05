#!/bin/bash
# bench-shapes.sh <shape> <engine> [env...]: main 0.1.3 against Rerail-on-Datalog, step by step, in one shape:
#   full      300 files x all rules (317): cold warm append body comment import rule  (bench-steps.sh's table)
#   one-file  1 file x all rules (317):    cold warm append
#   one-rule  300 files x 1 rule (B101):   cold warm append rule
# Inputs (never clean them up): corpus0, corpus1, pack-B/home-B, pack-1/home-1, rules/B-now, rules/B-one, rs-now.
# CPU = user + sys from /usr/bin/time (-l on macOS, -v on Linux); peak = footprint (RSS also shown: it counts the
# store's file map). Linux reports no footprint: its column is the RSS there.
# LOGIC_ARGS: more arguments to the engine's `logic` (`--metal`); SKIP_MAIN=1: main is not run (a second engine pass);
# PROFILE_DIR: each step's engine profile in PROFILE_DIR/<step> (RERAIL_PROFILE; it costs CPU: attribution only).
set -u
SP=${SP:-${RERAIL_SHARED:?set SP, or RERAIL_SHARED to the shared data folder}/bench/step-vs-main}
CLI=${CLI:-$SP/main-pkg/node_modules/@neralabs/rerail/dist/cli/cli.js}
SHAPE=$1; ENGINE=$2; shift 2; EXTRA=("RERAIL_SQL_STRICT=1" "$@")
case $SHAPE in
  full)     CORPUS=$SP/corpus0; RULES=$SP/rules/B-now; HOME_=$SP/home-B; PACK=$SP/pack-B; STEPS="cold warm append body comment import rule" ;;
  one-file) CORPUS=$SP/corpus1; RULES=$SP/rules/B-now; HOME_=$SP/home-B; PACK=$SP/pack-B; STEPS="cold warm append" ;;
  one-rule) CORPUS=$SP/corpus0; RULES=$SP/rules/B-one; HOME_=$SP/home-1; PACK=$SP/pack-1; STEPS="cold warm append rule" ;;
  *) echo "shape: full, one-file or one-rule"; exit 2 ;;
esac
R=${OUT:-$PWD/tmp/bench}/run-$SHAPE  # run outputs: the caller's ./tmp, never the shared inputs
mkdir -p "$R"
# The engine maps files only in a folder that is the user's alone (decision 0574): a run folder made before, or
# under a umask that lets the group search it, refuses every step.
chmod 700 "$R"
# The "rule" step edits main's copy of B101, and main's CLI writes its home: both run on copies here, never on
# the shared inputs (a home's pack link is relative: ../../../../pack-X, so the two stay side by side).
rm -rf "$R/$(basename $PACK)" "$R/$(basename $HOME_)"; cp -R "$PACK" "$HOME_" "$R/"
PACK=$R/$(basename $PACK); HOME_=$R/$(basename $HOME_)
# A run directory used before holds the last run's copies: `cp -R` would copy into them (the corpus twice over).
rm -rf "$R/corpus-dl" "$R/corpus-main" "$R/rules" "$R/packs" "$R"/dl-* "$R"/main-* "$R/store.sqlite"*
cp -R $CORPUS $R/corpus-dl; cp -R $CORPUS $R/corpus-main
(cd $R/corpus-main && git init -q && find . -name "*.py" -print0 | xargs -0 git add -- && git -c user.email=b@example.com -c user.name=bench commit -qm corpus)
cp -R $RULES $R/rules; cp -R $SP/rs-now/packs $R/packs
cp $PACK/rules/bandit-b101-assert-used.json $R/b101.json.orig
file=_internal/bootstrap_observation.py
echo "$SHAPE: $(find $R/corpus-dl -name '*.py' | wc -l | tr -d ' ') files, $(ls $R/rules | wc -l | tr -d ' ') Datalog rules, main $(RERAIL_HOME=$HOME_ RERAIL_AUTOSTART=0 node $CLI packs list | head -1 | sed 's/.*: //;s/ *(from.*//'); editing $file; engine $ENGINE"

# The system's `time`: macOS's -l, GNU's -v (a Linux host), each read by `measure`.
case $(uname) in Darwin) TIME=(/usr/bin/time -l) ;; *) TIME=(/usr/bin/time -v) ;; esac
# A file's text replaced in place (BSD and GNU `sed -i` differ).
subst() { # <from> <to> <file>
  python3 -I -c 'import sys; a,b,p=sys.argv[1:]; s=open(p).read(); open(p,"w").write(s.replace(a,b))' "$1" "$2" "$3"
}

edit() { # <step> <corpus>
  local t=$2/$file
  case $1 in
    append) printf '\n\ndef _t31_added(x):\n    assert x, "edited"\n    return x\n' >> "$t" ;;
    body) python3 -I -c 'import re,sys; p=sys.argv[1]; s=open(p).read(); m=re.search(r"^( *)def [^\n]*:\n", s, re.M); i=m.end(); ind=re.match(r"[ \t]*", s[i:]).group(0) or m.group(1)+"    "; open(p,"w").write(s[:i]+ind+"_t31_local = 0\n"+s[i:])' "$t" ;;
    comment) python3 -I -c 'import re,sys; p=sys.argv[1]; s=open(p).read(); m=re.search(r"^( *)def ", s, re.M); open(p,"w").write(s[:m.start()]+m.group(1)+"# t31: a comment\n"+s[m.start():])' "$t" ;;
    import) python3 -I -c 'import sys; p=sys.argv[1]; s=open(p).read(); open(p,"w").write("import json as _t31_json\n"+s)' "$t" ;;
  esac
}
measure() { # <log> -> "cpu wall rssMB footprintMB" (macOS's `time -l` or GNU's `time -v`)
  awk '/ real /{w=$1; c=$3+$5} /maximum resident/{p=$1/1048576} /peak memory footprint/{f=$1/1048576}
       /User time \(seconds\)/{u=$NF} /System time \(seconds\)/{y=$NF; c=u+y}
       /Elapsed \(wall clock\)/{n=split($NF,t,":"); w=0; for(i=1;i<=n;i++) w=w*60+t[i]}
       /Maximum resident set size \(kbytes\)/{p=$NF/1024; gnu=1}
       END {if (gnu && !f) f=p; printf "%.2f %.2f %.0f %.0f", c, w, p, f}' "$1"
}

printf "%-8s %-8s %8s %8s %8s %8s %9s  %s\n" step engine cpu_s wall_s rss_MB foot_MB findings note
for r in $STEPS; do
  if [ $r = rule ]; then
    subst 'Replace this assert with' 'Replace this assert statement with' $R/rules/bandit-b101-assert-used.rerail
    subst 'Replace this assert with' 'Replace this assert statement with' $PACK/rules/bandit-b101-assert-used.json
  elif [ $r != cold ] && [ $r != warm ]; then
    edit $r $R/corpus-dl; edit $r $R/corpus-main
  fi
  P=(); [ -n "${PROFILE_DIR:-}" ] && P=("RERAIL_PROFILE=$PROFILE_DIR/$r")
  env "${EXTRA[@]}" ${P[@]+"${P[@]}"} RERAIL_TAPE_CACHE=$R/store.sqlite RERAIL_RR_LIB=$SP/rs-now/lib nice -n 19 "${TIME[@]}" "$ENGINE" logic $R/rules $R/corpus-dl $R/dl-$r --chunk 1000000 ${LOGIC_ARGS:-} > $R/dl-$r.log 2>&1
  rc=$?; "$ENGINE" csv $R/dl-$r > /dev/null 2>&1; f=$( [ -f $R/dl-$r/violation.csv ] && wc -l < $R/dl-$r/violation.csv | tr -d ' ' || echo '?')
  set -- $(measure $R/dl-$r.log); printf "%-8s %-8s %8s %8s %8s %8s %9s  %s\n" $r datalog $1 $2 $3 $4 $f "rc=$rc $(grep -o '[0-9]* components native' $R/dl-$r.log | head -1)"
  [ "${SKIP_MAIN:-}" = 1 ] && continue
  RERAIL_HOME=$HOME_ RERAIL_AUTOSTART=0 nice -n 19 "${TIME[@]}" node $CLI scan --repo $R/corpus-main --scope repository --pack python --json --no-send > $R/main-$r.json 2> $R/main-$r.log
  rc=$?; f=$(python3 -I -c 'import json,sys; j=json.load(open(sys.argv[1])); print(len(j["violations"]))' $R/main-$r.json 2>/dev/null || echo '?')
  set -- $(measure $R/main-$r.log); printf "%-8s %-8s %8s %8s %8s %8s %9s  %s\n" $r main $1 $2 $3 $4 $f "rc=$rc"
done
cp $R/b101.json.orig $PACK/rules/bandit-b101-assert-used.json
echo "load at end: $(uptime | sed 's/.*averages: //')"
