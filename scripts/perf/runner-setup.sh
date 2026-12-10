#!/bin/bash
# Sets up the performance runner (perf-runner.yml's instance) as root, over Session Manager. Idempotent: run it again
# after changing it.
#
#   [RUNNER_TOKEN=<GitHub runner registration token>] runner-setup.sh
#
# - What the runners need (benchmark/README.md, "Every night"): GNU time, taskset, a systemd user manager for the
#   runner's user (shipbar caps each run in a `systemd-run --user` scope), Node 24, rustup (rust-toolchain.toml picks
#   the toolchain), git-lfs, zstd, python3, the AWS CLI, and the C toolchain the engine's grammars compile with.
# - Nothing else runs: the background package timers are off, so they never land in a measurement.
# - With RUNNER_TOKEN: the GitHub Actions runner, label perf-linux, in the organisation's rerail-perf runner group, as
#   a service of the `runner` user with that user's systemd manager reachable. Linger stays on: shipbar's
#   `systemd-run --user` needs the user manager while a job runs. The token never goes on a command line.
# - The machine stops itself once idle (rerail-perf-idle): 30 minutes after boot, the last job, or the last
#   /run/rerail-perf-hold (touch it to keep the machine up for work by hand; it is gone at the next boot).
set -euo pipefail
token=${RUNNER_TOKEN:-}
export DEBIAN_FRONTEND=noninteractive

apt-get update -q
apt-get install -yq build-essential clang cmake pkg-config libssl-dev git git-lfs zstd python3 time jq unzip curl \
  sqlite3 ca-certificates util-linux dbus-user-session

# Background work that would land in a measurement.
systemctl disable --now unattended-upgrades.service apt-daily.timer apt-daily-upgrade.timer man-db.timer 2>/dev/null || true
snap refresh --hold >/dev/null 2>&1 || true

if ! command -v aws >/dev/null; then
  curl -fsSL "https://awscli.amazonaws.com/awscli-exe-linux-x86_64.zip" -o /tmp/awscli.zip
  unzip -qo /tmp/awscli.zip -d /tmp && /tmp/aws/install --update && rm -rf /tmp/aws /tmp/awscli.zip
fi

if ! node --version 2>/dev/null | grep -q '^v24\.'; then
  curl -fsSL https://deb.nodesource.com/setup_24.x | bash -
  apt-get install -yq nodejs
fi

id runner >/dev/null 2>&1 || useradd --create-home --shell /bin/bash runner
loginctl enable-linger runner
uid=$(id -u runner)
as_runner() { sudo -u runner -H env XDG_RUNTIME_DIR="/run/user/$uid" bash -lc "$1"; }
as_runner 'command -v rustup >/dev/null || curl -fsSL https://sh.rustup.rs | sh -s -- -y --profile minimal --default-toolchain none'
as_runner 'git lfs install --skip-repo >/dev/null'

# The idle stop.
cat > /usr/local/sbin/rerail-perf-idle <<'EOF'
#!/bin/bash
# Stops the machine 30 minutes after it was last busy: boot, a runner job, or /run/rerail-perf-hold.
busy=/run/rerail-perf-busy
[ -e "$busy" ] || touch "$busy"
if pgrep -f Runner.Worker >/dev/null || [ -e /run/rerail-perf-hold ]; then touch "$busy"; exit 0; fi
[ $(( $(date +%s) - $(stat -c %Y "$busy") )) -ge 1800 ] && /usr/sbin/shutdown -h now "rerail-perf: idle"
exit 0
EOF
chmod 755 /usr/local/sbin/rerail-perf-idle
cat > /etc/systemd/system/rerail-perf-idle.service <<'EOF'
[Unit]
Description=Stop the performance runner when idle
[Service]
Type=oneshot
ExecStart=/usr/local/sbin/rerail-perf-idle
EOF
cat > /etc/systemd/system/rerail-perf-idle.timer <<'EOF'
[Unit]
Description=Check every 5 minutes whether the performance runner is idle
[Timer]
OnBootSec=5min
OnUnitActiveSec=5min
[Install]
WantedBy=timers.target
EOF
systemctl daemon-reload
systemctl enable --now rerail-perf-idle.timer

[ -n "$token" ] || { echo "runner-setup: no token, the GitHub runner is left as it is"; exit 0; }

dir=/home/runner/actions-runner
if [ ! -x "$dir/config.sh" ]; then
  version=$(curl -fsSL https://api.github.com/repos/actions/runner/releases/latest | jq -r .tag_name | sed 's/^v//')
  as_runner "mkdir -p $dir && cd $dir && curl -fsSL https://github.com/actions/runner/releases/download/v$version/actions-runner-linux-x64-$version.tar.gz | tar xz"
fi
if [ ! -f "$dir/.runner" ]; then
  # The token goes on stdin and into config.sh's environment (ACTIONS_RUNNER_INPUT_TOKEN), never on a command line.
  printf '%s' "$token" | as_runner "cd $dir && ACTIONS_RUNNER_INPUT_TOKEN=\"\$(cat)\" ./config.sh --unattended --replace --url https://github.com/neralabs --name rerail-perf-runner --labels perf-linux --runnergroup rerail-perf --work _work"
fi
(cd "$dir" && ./svc.sh install runner >/dev/null 2>&1 || true)
service=$(cat "$dir/.service")
mkdir -p "/etc/systemd/system/$service.d"
cat > "/etc/systemd/system/$service.d/user-manager.conf" <<EOF
[Service]
Environment=XDG_RUNTIME_DIR=/run/user/$uid
Environment=DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/$uid/bus
EOF
systemctl daemon-reload
# One start, after the drop-in is in place: `enable --now` and then a restart would cut short a job the runner took
# between the two (a registered runner takes a queued job within seconds). A re-run restarts a running service, so
# run it again only while the runner is idle.
systemctl enable "$service"
systemctl restart "$service"
echo "runner-setup: $service running"
