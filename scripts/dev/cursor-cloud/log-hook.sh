#!/bin/sh
# A Cursor hook for .github/workflows/cursor-cloud.yml's agents (`ci-hook.sh log`, on every event the Build's
# .cursor/hooks.json lists, once ci-vm.sh's set-up is ready): appends each payload
# Cursor sends, with the time it came, to /tmp/cursor-hook-payloads.jsonl, then copies that log, the VM's build
# times and Rerail's state into the agent's artifacts folder, where the workflow downloads them. It allows everything
# and never fails the hook.
{
  printf '{"at":"%s","payload":' "$(date -u +%Y-%m-%dT%H:%M:%SZ)"
  cat
  printf '}\n'
} >>/tmp/cursor-hook-payloads.jsonl 2>/dev/null

for artifacts in /opt/cursor/artifacts "$PWD/artifacts"; do
  if mkdir -p "$artifacts/rerail-cloud-ci" 2>/dev/null && [ -w "$artifacts/rerail-cloud-ci" ]; then
    out="$artifacts/rerail-cloud-ci"
    cp /tmp/cursor-hook-payloads.jsonl "$out/" 2>/dev/null
    cp "$HOME/rerail-cloud-ci/times.txt" "$out/" 2>/dev/null
    for file in "$HOME"/.rerail/rerail.sqlite* "$HOME/.rerail/hook-failures.jsonl" "$HOME/.rerail/daemon.log"; do
      [ -f "$file" ] && cp "$file" "$out/" 2>/dev/null
    done
    break
  fi
done
echo '{}'
