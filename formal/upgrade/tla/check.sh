#!/usr/bin/env bash
# Model-checks one design against one or more properties with TLC.
#
#   check.sh DESIGN [--compat customer|general] [--bounds full|ci] [--scenario NAME] [--fair] [--rename] PROPERTY...
#
# DESIGN is a file in designs/ (without .cfg). A property that is an invariant is checked as one;
# UpdateWritesNoRepoFile and EveryRuleRunsEventually are temporal (the latter needs --fair).
# --rename makes `rerail rules move` write another id than the rule's (IdStable's own check).
# TLA2TOOLS names tla2tools.jar (default: ./tla2tools.jar beside this script). TLC_TRACE=<file.json>
# writes a counterexample as JSON, which trace.py prints as the changes from state to state.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
design="$1"; shift
compat=general bounds=ci scenario=all spec=Spec moveid=MCMoveId props=()
while (($#)); do
  case "$1" in
    --compat) compat="$2"; shift 2 ;;
    --bounds) bounds="$2"; shift 2 ;;
    --scenario) scenario="$2"; shift 2 ;;
    --fair) spec=FairSpec; shift ;;
    --rename) moveid=MCMoveIdRenamed; shift ;;
    *) props+=("$1"); shift ;;
  esac
done
((${#props[@]})) || { echo "name at least one property" >&2; exit 2; }

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
cp "$here"/UpgradeTeam.tla "$here"/MC.tla "$work"/
{
  echo "SPECIFICATION $spec"
  if [[ "$bounds" = ci ]]; then
    sed -e "s/MoveId <- MCMoveId/MoveId <- $moveid/" \
        -e 's/Packs = {"pa", "pb"}/Packs = {"pb"}/' \
        -e 's/PackOf <- MCPackOf/PackOf <- MCOnePackOf/' \
        -e 's/TeamIds = {"rt"}/TeamIds = {}/' \
        -e 's/NewOf <- MCNewOf/NewOf <- MCNoNewOf/' "$here/team.cfg.inc"
  else
    sed "s/MoveId <- MCMoveId/MoveId <- $moveid/" "$here/team.cfg.inc"
  fi
  case "$scenario" in
    all) actions='update downgrade packs personal add retire record migrate crash push pull move' ;;
    update) actions='update downgrade packs' ;;
    personal) actions='update downgrade personal add' ;;
    configuration) actions='update migrate crash push pull downgrade' ;;
    retirement) actions='update move push pull record retire' ;;
    identity) actions='update move' ;;
    rollout) actions='update packs personal migrate crash push pull record' ;;
    *) echo "unknown --scenario $scenario" >&2; exit 2 ;;
  esac
  printf '  Actions = {'
  separator=''
  for action in $actions; do printf '%s"%s"' "$separator" "$action"; separator=', '; done
  printf '}\n'
  case "$compat" in
    # The customer's corpus: every rule's 0.2.x text runs unchanged on 0.3.
    customer) echo '  Compat = {"ra", "rb", "rt", "k1", "ks", "n1", "ks-renamed"}' ;;
    # A pack rule (rb) and a library rule (k1) use what 0.3.0 changed, and must be rewritten.
    general) echo '  Compat = {"ra", "rt", "ks", "n1", "ks-renamed"}' ;;
    *) echo "unknown --compat $compat" >&2; exit 2 ;;
  esac
  case "$bounds" in
    full) printf '  MaxDowngrades = 1\n  MaxCrashes = 1\n' ;;
    ci) printf '  MaxDowngrades = 1\n  MaxCrashes = 1\n' ;;
    *) echo "unknown --bounds $bounds" >&2; exit 2 ;;
  esac
  sed -n '/^CONSTANTS/,$p' "$here/designs/$design.cfg" | sed 1d
  for p in "${props[@]}"; do
    case "$p" in
      UpdateWritesNoRepoFile|EveryRuleRunsEventually) echo "PROPERTY $p" ;;
      *) echo "INVARIANT $p" ;;
    esac
  done
} > "$work/MC.cfg"
jar="${TLA2TOOLS:-$here/tla2tools.jar}"
cd "$work"
trace=()
[[ -n "${TLC_TRACE:-}" ]] && trace=(-dumpTrace json "$TLC_TRACE")
nice -n 19 java -XX:+UseParallelGC -Xmx"${TLC_HEAP:-2g}" -cp "$jar" tlc2.TLC -workers "${TLC_WORKERS:-2}" \
  -deadlock -cleanup "${trace[@]}" -config MC.cfg MC
