#!/usr/bin/python3
"""Provisions a farm host, the same on every one of its system (farm 75; README, "Provisioning a
Linux host"; Macs from farm 77):

    scripts/build/farm/provision.py [HOST...]   (default: every enabled Linux host that runs now, and every Mac)

A Mac (`mac_script`): rustup, the toolchain, cargo-nextest at this Mac's version, git-lfs (by
Homebrew), and Xcode's Metal Toolchain, a component Xcode downloads apart from itself
(`xcodebuild -downloadComponent MetalToolchain`), without which `xcrun metal` fails and every Metal
build and test with it. Xcode itself is installed by a person: a Mac without it is reported.

A Linux host:

- the build packages (`PACKAGES`) and docker, with the host user in its group, where the user has
  sudo, else through docker (apt in the host's root, from a container) where the user is in its
  group;
- idle work's slice (CPUWeight=idle, top level) and its daemon's service (README, "Idle work");
- with sudo, no unattended upgrades (a background apt run is noise in a benchmark);
- rustup, the toolchain of rust-toolchain.toml with aarch64-apple-darwin's std (the Mac compiles),
  and cargo-nextest at this Mac's version (`setup` records both in `provision.json`);
- the farm's patched sccache for the host's compile cache, the build `host-sccache` keeps for the
  architecture, sent when the host's stamp differs.

Each step is checked first, so a provisioned host costs one ssh round trip. `setup` runs it on every
running Linux host, and `guest.start` on each guest it starts, before the guest takes a command: a
guest stopped at `setup`, or made after it, is provisioned all the same.
"""
import json
import os
import shlex
import subprocess
import sys

sys.path.insert(0, os.path.dirname(os.path.realpath(__file__)))
import farm  # noqa: E402

SLICE = "rerailidle.slice"  # no dash: a dash in a slice's name nests it in another
SERVICE = "rerail-farm-idle.service"
PACKAGES = "build-essential cmake clang libclang-dev libssl-dev pkg-config git git-lfs zstd python3"
FARM_DIR = "f=${XDG_CACHE_HOME:-$HOME/.cache}/rerail-farm"


def pins():
    """{"toolchain", "nextest"}: what `setup` recorded from this checkout and this Mac."""
    try:
        return json.load(open(os.path.join(farm.SHARE, "provision.json")))
    except (OSError, ValueError):
        return None


def script(toolchain, nextest):
    """The host's side: each step checked, done when missing; one line per change or lack, and last
    `= ARCH STAMP` (the sccache install's)."""
    tc = shlex.quote(toolchain)
    return f"""set -u
{FARM_DIR}
r=$HOME/.cargo/bin/rustup
su=; sudo -n true 2>/dev/null && su=1
dk=; [ -z "$su" ] && command -v docker >/dev/null 2>&1 && id -nG "$(id -un)" | grep -qw docker && dk=1
# Root: sudo, else (no sudo, but in the docker group) a privileged container in the host's own
# namespaces (PID 1's), from the farm's image.
asroot() {{
  if [ -n "$su" ]; then sudo -n sh -c "$1"
  elif [ -n "$dk" ]; then docker run --rm --privileged --pid=host --network host ubuntu:24.04 nsenter -t 1 -m -u -i -n -p sh -c "$1"
  else return 1; fi
}}
if command -v dpkg >/dev/null 2>&1; then
  miss=$(for p in {PACKAGES}; do dpkg -s $p >/dev/null 2>&1 || printf '%s ' $p; done)
  command -v docker >/dev/null 2>&1 || miss="$miss docker.io"
  if [ -n "$miss" ]; then
    if [ -z "$su$dk" ]; then
      echo "MISSING (no sudo, no docker): $miss"
    elif asroot "apt-get update -qq && DEBIAN_FRONTEND=noninteractive apt-get install -y -qq $miss" >/dev/null 2>&1; then
      echo "installed: $miss"
    else
      echo "FAILED: apt-get install $miss"
    fi
  fi
fi
if command -v docker >/dev/null 2>&1 && ! id -nG "$(id -un)" | grep -qw docker; then
  if [ -n "$su" ] && sudo -n usermod -aG docker "$(id -un)"; then echo "added to the docker group"; else echo "MISSING (no sudo): the docker group"; fi
fi
if [ -n "$su" ] && systemctl is-enabled -q unattended-upgrades 2>/dev/null; then
  sudo -n systemctl disable --now unattended-upgrades apt-daily.timer apt-daily-upgrade.timer >/dev/null 2>&1 && echo "unattended upgrades off"
fi
# Idle work's slice and daemon (farm 76; README, "Idle work"): a top-level slice at CPUWeight=idle, so
# what runs in it gives way to everything else on the machine (each ssh session is a cgroup of its
# own, and the kernel shares CPU between cgroups before priorities count), and the daemon that starts
# the jobs' supervisors in it. Stopped within 10 s, so it never holds a shutdown up.
if [ -d /run/systemd/system ]; then
  t=$(mktemp -d)
  printf '[Unit]\nDescription=Rerail farm: idle work, below all other work\n[Slice]\nCPUWeight=idle\n' > $t/{SLICE}
  cat > $t/{SERVICE} <<UNIT
[Unit]
Description=Rerail farm: idle work's daemon
[Service]
User=$(id -un)
Slice={SLICE}
Nice=19
Environment=HOME=$HOME
ExecStart=/bin/sh -c 'while [ ! -f "$f/idle.noindex/farm-agent" ]; do sleep 30; done; exec /usr/bin/python3 "$f/idle.noindex/farm-agent" idle-daemon'
Restart=always
RestartSec=30
KillMode=control-group
TimeoutStopSec=10
[Install]
WantedBy=multi-user.target
UNIT
  chmod 644 $t/*; chmod 755 $t
  if cmp -s $t/{SLICE} /etc/systemd/system/{SLICE} && cmp -s $t/{SERVICE} /etc/systemd/system/{SERVICE} && systemctl is-active -q {SERVICE}; then :
  elif [ -z "$su$dk" ]; then echo "MISSING (no sudo, no docker): idle work's slice"
  elif asroot "cp $t/{SLICE} $t/{SERVICE} /etc/systemd/system/ && systemctl daemon-reload && systemctl enable -q {SERVICE} && systemctl restart {SERVICE}" >/dev/null 2>&1; then
    echo "idle work's slice and daemon installed"
  else
    echo "FAILED: idle work's slice and daemon"
  fi
  rm -rf $t
fi
if [ ! -x $r ]; then
  curl --proto =https --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --no-modify-path --default-toolchain none --profile minimal >/dev/null 2>&1 && echo "installed rustup" || echo "FAILED: rustup"
fi
if ! $r toolchain list 2>/dev/null | grep -q '^'{tc}; then
  $r toolchain install {tc} --profile minimal >/dev/null 2>&1 && echo "installed toolchain {toolchain}" || echo "FAILED: toolchain {toolchain}"
fi
if ! $r target list --installed --toolchain {tc} 2>/dev/null | grep -qx aarch64-apple-darwin; then
  $r target add --toolchain {tc} aarch64-apple-darwin >/dev/null 2>&1 && echo "added aarch64-apple-darwin's std" || echo "FAILED: aarch64-apple-darwin's std"
fi
v=$($HOME/.cargo/bin/cargo-nextest nextest --version 2>/dev/null | head -1 | cut -d' ' -f2)
if [ "$v" != {shlex.quote(nextest)} ]; then
  case $(uname -m) in aarch64) a=linux-arm;; *) a=linux;; esac
  curl -LsSf https://get.nexte.st/{shlex.quote(nextest)}/$a | tar zxf - -C $HOME/.cargo/bin && echo "cargo-nextest {nextest} (was ${{v:-none}})" || echo "FAILED: cargo-nextest {nextest}"
fi
echo "= $(uname -m) $(cat $f/bin/sccache.stamp 2>/dev/null || echo none)"
"""


def mac_script(toolchain, nextest):
    """A Mac's side, as `script`'s: one line per change or lack, and last `= mac`."""
    tc = shlex.quote(toolchain)
    return f"""set -u
r=$HOME/.cargo/bin/rustup
PATH=/opt/homebrew/bin:/usr/local/bin:$PATH
if [ ! -x $r ]; then
  curl --proto =https --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --no-modify-path --default-toolchain none --profile minimal >/dev/null 2>&1 && echo "installed rustup" || echo "FAILED: rustup"
fi
if ! $r toolchain list 2>/dev/null | grep -q '^'{tc}; then
  $r toolchain install {tc} --profile minimal >/dev/null 2>&1 && echo "installed toolchain {toolchain}" || echo "FAILED: toolchain {toolchain}"
fi
v=$($HOME/.cargo/bin/cargo-nextest nextest --version 2>/dev/null | head -1 | cut -d' ' -f2)
if [ "$v" != {shlex.quote(nextest)} ]; then
  curl -LsSf https://get.nexte.st/{shlex.quote(nextest)}/mac | tar zxf - -C $HOME/.cargo/bin && echo "cargo-nextest {nextest} (was ${{v:-none}})" || echo "FAILED: cargo-nextest {nextest}"
fi
if ! command -v git-lfs >/dev/null 2>&1; then
  if command -v brew >/dev/null 2>&1; then
    brew install -q git-lfs >/dev/null 2>&1 && echo "installed git-lfs" || echo "FAILED: git-lfs (brew install git-lfs)"
  else
    echo "MISSING: git-lfs (no Homebrew)"
  fi
fi
if ! xcode-select -p 2>/dev/null | grep -q '[.]app/'; then
  echo "MISSING: Xcode (installed by a person; then sudo xcode-select -s /Applications/Xcode.app)"
elif ! xcrun metal --version >/dev/null 2>&1; then
  xcodebuild -downloadComponent MetalToolchain >/dev/null 2>&1 && xcrun metal --version >/dev/null 2>&1 \\
    && echo "installed the Metal Toolchain" || echo "FAILED: the Metal Toolchain (xcodebuild -downloadComponent MetalToolchain)"
fi
echo "= mac"
"""


def send_sccache(host, arch, have):
    """The architecture's built sccache, sent when the host's stamp differs: a line, or None."""
    binary = os.path.join(farm.SHARE, "host-sccache", f"linux-{arch}", "sccache")
    try:
        stamp = open(binary + ".stamp").read().strip()
    except OSError:
        return f"MISSING: no sccache built for linux-{arch} here (scripts/build/farm/host-sccache {host} builds it)"
    if stamp == have:
        return None
    cmd = (f"{FARM_DIR}; mkdir -p $f/bin && cat > $f/bin/sccache.tmp && chmod 755 $f/bin/sccache.tmp && "
           f"$f/bin/sccache.tmp --version >/dev/null && mv $f/bin/sccache.tmp $f/bin/sccache && echo {stamp} > $f/bin/sccache.stamp")
    out = subprocess.run(farm.ssh(host, cmd, "health"), input=open(binary, "rb").read(), capture_output=True, timeout=600)
    if out.returncode:
        return f"FAILED: sccache: {out.stderr.decode(errors='replace').strip()[-200:]}"
    return "installed the farm's sccache"


def provision(host):
    """Provisions host `host` (Linux or a Mac): (ok, [what changed or is missing])."""
    p = pins()
    if p is None:
        return False, ["no provision.json here: run scripts/build/farm/setup"]
    mac = farm.host_os(farm.entry(host)) == "macos"
    try:
        out = subprocess.run(farm.ssh(host, "sh -s", "health"),
                             input=(mac_script if mac else script)(p["toolchain"], p["nextest"]),
                             capture_output=True, text=True, timeout=1800)
    except subprocess.TimeoutExpired:
        return False, ["timed out"]
    lines = out.stdout.strip().splitlines()
    if not lines or not lines[-1].startswith("= "):
        return False, [f"not reached: {out.stderr.strip()[-200:]}"]
    last = lines.pop().split()
    if mac:  # (its compile cache is `host-sccache`'s, run by setup)
        return not any(x.startswith(("FAILED", "MISSING")) for x in lines), lines
    _, arch, have = last
    try:
        s = send_sccache(host, arch, have)
    except subprocess.TimeoutExpired:
        s = "FAILED: sccache: timed out"
    if s:
        lines.append(s)
    return not any(x.startswith(("FAILED", "MISSING")) for x in lines), lines


def main(argv):
    if argv:
        names = argv
    else:
        import guest
        names = [h["name"] for h in farm.hosts() if h.get("enabled", True) and farm.host_os(h) in ("linux", "macos")
                 and (h.get("tests", True) or h.get("mirror", True))
                 and not (guest.spec(h)[1] and guest.record(guest.spec(h)[0]["name"]).get("state") != "running")]
    bad = 0
    for n in names:
        ok, lines = provision(n)
        bad += not ok
        print(f"{n}: " + ("; ".join(lines) if lines else "provisioned"), flush=True)
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
