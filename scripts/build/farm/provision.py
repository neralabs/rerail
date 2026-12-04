#!/usr/bin/python3
"""Provisions a Linux farm host, the same on every one (farm 75; README, "Provisioning a Linux host"):

    scripts/build/farm/provision.py [HOST...]   (default: every enabled Linux host that runs now)

- the build packages (`PACKAGES`) and docker, with the host user in its group, where the user has
  sudo, else through docker (apt in the host's root, from a container) where the user is in its
  group;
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

PACKAGES = "build-essential cmake clang libclang-dev libssl-dev pkg-config git zstd python3"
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
if command -v dpkg >/dev/null 2>&1; then
  miss=$(for p in {PACKAGES}; do dpkg -s $p >/dev/null 2>&1 || printf '%s ' $p; done)
  command -v docker >/dev/null 2>&1 || miss="$miss docker.io"
  if [ -n "$miss" ]; then
    if [ -n "$su" ]; then
      sudo -n apt-get update -qq >/dev/null 2>&1
      if sudo -n DEBIAN_FRONTEND=noninteractive apt-get install -y -qq $miss >/dev/null 2>&1; then echo "installed: $miss"; else echo "FAILED: apt-get install $miss"; fi
    elif id -nG "$(id -un)" | grep -qw docker; then
      # No sudo, but docker: apt as root in the host's own root, from a container (the farm's image).
      if docker run --rm --network host -v /:/host ubuntu:24.04 chroot /host sh -c "apt-get update -qq && DEBIAN_FRONTEND=noninteractive apt-get install -y -qq $miss" >/dev/null 2>&1; then
        echo "installed (through docker): $miss"
      else
        echo "FAILED: apt-get install $miss (through docker)"
      fi
    else
      echo "MISSING (no sudo, no docker): $miss"
    fi
  fi
fi
if command -v docker >/dev/null 2>&1 && ! id -nG "$(id -un)" | grep -qw docker; then
  if [ -n "$su" ] && sudo -n usermod -aG docker "$(id -un)"; then echo "added to the docker group"; else echo "MISSING (no sudo): the docker group"; fi
fi
if [ -n "$su" ] && systemctl is-enabled -q unattended-upgrades 2>/dev/null; then
  sudo -n systemctl disable --now unattended-upgrades apt-daily.timer apt-daily-upgrade.timer >/dev/null 2>&1 && echo "unattended upgrades off"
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
    """Provisions Linux host `host`: (ok, [what changed or is missing])."""
    p = pins()
    if p is None:
        return False, ["no provision.json here: run scripts/build/farm/setup"]
    try:
        out = subprocess.run(farm.ssh(host, "sh -s", "health"), input=script(p["toolchain"], p["nextest"]),
                             capture_output=True, text=True, timeout=1800)
    except subprocess.TimeoutExpired:
        return False, ["timed out"]
    lines = out.stdout.strip().splitlines()
    if not lines or not lines[-1].startswith("= "):
        return False, [f"not reached: {out.stderr.strip()[-200:]}"]
    _, arch, have = lines.pop().split()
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
        names = [h["name"] for h in farm.hosts() if h.get("enabled", True) and farm.host_os(h) == "linux"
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
