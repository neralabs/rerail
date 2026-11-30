#!/bin/sh
# A Cursor hook for .github/workflows/cursor-cloud.yml's agents (`ci-hook.sh log`, on every event the Build's
# .cursor/hooks.json lists, once ci-vm.sh's set-up is ready): appends each payload
# Cursor sends, with the time it came, to /tmp/cursor-hook-payloads.jsonl, then copies that log, the VM's build
# times, `git status` after set-up and at a turn's end (`stop`), Rerail's state and its session ledgers (the steers it
# delivered) into the agent's artifacts folder, where the workflow downloads them for check-run.mjs. It allows
# everything and never fails the hook.
state="$HOME/rerail-cloud-ci"
# This call's own payload, read once: the stop test reads it, not the shared log, which another hook may have appended
# to meanwhile. The log line goes out in one printf: one write for a small payload, so hooks running at once don't
# interleave theirs; a large one can be split, and check-run.mjs counts a torn line as unreadable.
payload="$(cat)"
printf '{"at":"%s","payload":%s}\n' "$(date -u +%Y-%m-%dT%H:%M:%SZ)" "$payload" >>/tmp/cursor-hook-payloads.jsonl 2>/dev/null

if printf '%s' "$payload" | grep -Eq '"hook_event_name": ?"stop"'; then
  git status --short >"$state/git-status-turn-end.txt" 2>&1
fi

for artifacts in /opt/cursor/artifacts "$PWD/artifacts"; do
  if mkdir -p "$artifacts/rerail-cloud-ci" 2>/dev/null && [ -w "$artifacts/rerail-cloud-ci" ]; then
    out="$artifacts/rerail-cloud-ci"
    cp /tmp/cursor-hook-payloads.jsonl "$out/" 2>/dev/null
    for file in "$state/times.txt" "$state/git-status.txt" "$state/git-status-turn-end.txt" \
      "$HOME"/.rerail/rerail.sqlite* "$HOME/.rerail/hook-failures.jsonl" "$HOME/.rerail/daemon.log"; do
      [ -f "$file" ] && cp "$file" "$out/" 2>/dev/null
    done
    for ledger in .rerail/sessions/*/events.jsonl; do
      [ -f "$ledger" ] && cp "$ledger" "$out/ledger-$(basename "$(dirname "$ledger")").jsonl" 2>/dev/null
    done
    break
  fi
done
echo '{}'
