"""The farm's guests: hosts that are virtual machines on another machine (README, "Guests") — a
Linux VM on a Mac (Lima, OrbStack), a Windows VM on a Mac (Parallels), WSL on a Windows PC. A
guest takes its machine's memory while it runs, and a VM gives little of it back while it idles,
so a guest runs only while the farm uses it:

  - started when a command needs it (`test-remote`, when no running host of its OS has a free test
    slot), in the background (`guests start`), sized as it starts: its CPUs and memory from what its
    machine has then (`size`);
  - stopped once idle (`guests watch`, every WATCH_SECONDS, run by this Mac's LaunchAgent): no
    test slot, compile slot or copy of a checkout held there for its `idle_minutes` (IDLE_MINUTES).

A guest's entry carries `"guest": {"on": PARENT, "kind": KIND, "vm": NAME}`: PARENT is "local"
(this Mac) or the ssh name of its machine (a Mac's shell, or Windows' PowerShell for WSL); KIND is
lima, orb, parallels or wsl; NAME the VM's (or WSL distribution's) own name. Optional: `cpus`,
`memory_gb` or `memory_fraction` (of the machine's memory; FRACTION, LOCAL_FRACTION here),
`idle_minutes`. A Windows host on a guest (`shares`) is that guest's.

Its record (`state/guests/NAME.json`) is what the farm reads: `state` (running, stopped, starting,
stopping), the size it started with, when it last worked. `farm.health` takes a guest that is not
running as not usable without probing it (no back-off: it is not down), and the dashboard shows
each guest on its machine.
"""
import fcntl
import glob
import json
import os
import shlex
import subprocess
import sys
import threading
import time

import farm

GB = 1 << 30
IDLE_MINUTES = 10
WATCH_SECONDS = 60
START_SECONDS = 300    # booted and answering ssh within this, else the start failed
RETRY_SECONDS = 600    # no new start this long after a failed one
FRACTION = 0.5         # of its machine's memory, at most
LOCAL_FRACTION = 0.25  # on this Mac, where the edit loop runs
RESERVE_GB = 4         # left to its machine beyond what it has available
MIN_GB = 4
HERE = os.path.dirname(os.path.realpath(__file__))
LIMA_PATH = "PATH=/opt/homebrew/bin:/usr/local/bin:$PATH; "
PRL = "PATH=/usr/local/bin:$PATH; "  # (a LaunchAgent's PATH has neither)


def log(message):
    """The guests' own log (`state/guests/log`), a line per start, stop and error: moved to `log.1`
    once over 2 MB, so the two stay under 4 MB."""
    path = farm.state("guests", "log")
    try:
        if os.path.getsize(path) > 2 << 20:
            os.replace(path, path + ".1")
    except OSError:
        pass
    with open(path, "a") as f:
        f.write(time.strftime("%Y-%m-%d %H:%M:%S ") + message + "\n")


def spec(host):
    """(the guest's own entry, its `guest` settings) for `host` (a Windows host: its machine's), or
    (None, None) when it is no guest."""
    if host is None:
        return None, None
    base = farm.shared_base(host)
    g = base.get("guest")
    return (base, g) if g else (None, None)


def guests():
    return [h for h in farm.hosts() if h.get("guest") and h.get("enabled", True)]


def path(name):
    return farm.state("guests", name + ".json")


def record(name):
    return farm.read_json(path(name), {})


def update(name, **values):
    r = record(name)
    r.update(values)
    farm.write_json(path(name), r)
    return r


def placement(g):
    """The machine a guest runs on, as the dashboard names it: this Mac, or a farm host (for WSL,
    the Windows host whose `windows_ssh` is the guest's `on`); None when it has no entry."""
    if g.get("kind") == "gce":
        return "Google Cloud"
    if g.get("kind") == "ec2":
        return "AWS"
    if g["on"] == "local":
        return "this Mac"
    if farm.entry(g["on"]):
        return g["on"]
    # WSL: its Windows machine's entry (the one reached at the guest's `on`).
    return next((h["name"] for h in farm.hosts() if h.get("windows_ssh") == g["on"]), None)


def on_parent(g, script, timeout=60):
    """Runs `script` on the guest's machine: sh on a Mac, PowerShell on Windows (wsl)."""
    if g["on"] == "local":
        cmd = ["/bin/sh", "-c", script]
    else:
        cmd = ["ssh", "-o", "BatchMode=yes", "-o", "ConnectTimeout=5", g["on"], script]
    try:
        out = subprocess.run(cmd, capture_output=True, text=True, timeout=timeout)
    except subprocess.TimeoutExpired:
        return None
    return out


# ---- each kind of guest: its state, its machine's size, and how it is sized, started and stopped

def mac_machine(g):
    """(total memory, available memory, cores) of a Mac: available is free, inactive, speculative
    and purgeable pages (what macOS hands out without swapping)."""
    out = on_parent(g, "sysctl -n hw.memsize hw.ncpu; vm_stat", 20)
    if out is None or out.returncode != 0:
        return None
    lines = out.stdout.splitlines()
    total, cores = int(lines[0]), int(lines[1])
    page = int(lines[2].split("page size of")[1].split()[0])
    pages = {}
    for line in lines[3:]:
        if ":" in line:
            k, v = line.split(":", 1)
            pages[k.strip()] = int(v.strip().rstrip(".") or 0) if v.strip().rstrip(".").isdigit() else 0
    avail = page * sum(pages.get(k, 0) for k in ("Pages free", "Pages inactive", "Pages speculative", "Pages purgeable"))
    return total, avail, cores


class Lima:
    def __init__(self, g):
        self.g, self.vm = g, shlex.quote(g["vm"])

    def state(self):
        out = on_parent(self.g, LIMA_PATH + f"limactl list --json {self.vm}", 30)
        if out is None or out.returncode != 0:
            return None
        try:
            status = json.loads(out.stdout.splitlines()[0])["status"].lower()
        except (ValueError, IndexError, KeyError):
            return None
        return status if status in ("running", "stopped") else "stopped" if status == "broken" else status

    def machine(self):
        return mac_machine(self.g)

    def size(self, cpus, gb):
        return on_parent(self.g, LIMA_PATH + f"limactl edit --tty=false {self.vm} --cpus {cpus} --memory {gb}", 60)

    def start(self):
        return on_parent(self.g, LIMA_PATH + f"limactl start --tty=false {self.vm}", START_SECONDS)

    def stop(self):
        return on_parent(self.g, LIMA_PATH + f"limactl stop {self.vm}", 180)


class Orb:
    """An OrbStack machine: OrbStack's one VM gives its memory back as it frees it, and stopping the
    machine frees what it holds. Its memory stays under OrbStack's own limit (`orb config`)."""
    ORB = "PATH=/usr/local/bin:/opt/homebrew/bin:$PATH; orb "

    def __init__(self, g):
        self.g, self.vm = g, g["vm"]

    def state(self):
        out = on_parent(self.g, self.ORB + "list -f json", 30)
        if out is None or out.returncode != 0:
            return None
        try:
            m = next((m for m in json.loads(out.stdout) if m.get("name") == self.vm), None)
        except ValueError:
            return None
        return None if m is None else m.get("state", "stopped").lower()

    def machine(self):
        m = mac_machine(self.g)
        out = on_parent(self.g, self.ORB + "config get memory_mib", 20)
        if m and out is not None and out.returncode == 0 and out.stdout.strip().isdigit():
            limit = int(out.stdout.strip()) << 20
            return min(m[0], limit), min(m[1], limit), m[2]
        return m

    def size(self, cpus, gb):
        vm = shlex.quote(self.vm)
        return on_parent(self.g, self.ORB + f"config set machine.{vm}.cpu {cpus} && " + self.ORB +
                         f"config set machine.{vm}.memory_mib {gb * 1024}", 60)

    def start(self):
        return on_parent(self.g, self.ORB + "start " + shlex.quote(self.vm), START_SECONDS)

    def stop(self):
        return on_parent(self.g, self.ORB + "stop " + shlex.quote(self.vm), 180)


class Parallels:
    """A Parallels VM: stopped by Windows' own shutdown (`prlctl stop`), killed only if that hangs."""
    def __init__(self, g):
        self.g, self.vm = g, shlex.quote(g["vm"])

    def state(self):
        out = on_parent(self.g, PRL + f"prlctl list -i {self.vm} | sed -n 's/^State: //p'", 30)
        if out is None or out.returncode != 0 or not out.stdout.strip():
            return None
        s = out.stdout.strip().lower()
        return "running" if s == "running" else "stopped" if s in ("stopped", "suspended") else s

    def machine(self):
        return mac_machine(self.g)

    def size(self, cpus, gb):
        return on_parent(self.g, PRL + f"prlctl set {self.vm} --cpus {cpus} --memsize {gb * 1024}", 60)

    def start(self):
        return on_parent(self.g, PRL + f"prlctl start {self.vm}", 120)

    def stop(self):
        out = on_parent(self.g, PRL + f"prlctl stop {self.vm}", 240)
        if out is None or out.returncode != 0:
            out = on_parent(self.g, PRL + f"prlctl stop {self.vm} --kill", 60)
        return out


class Wsl:
    """WSL on a Windows PC, through Windows' sshd (PowerShell). Started by the PC's task "Build farm
    WSL" (as the farm's account, which keeps the distribution running), stopped by ending the
    distribution and then WSL's VM (the farm account's own: a PC's user's WSL is apart). Sized in the account's `.wslconfig`,
    which WSL reads as its VM starts."""
    TASK = "Build farm WSL"

    def __init__(self, g):
        self.g, self.vm = g, g["vm"]

    def state(self):
        out = on_parent(self.g, "$env:WSL_UTF8=1; $r = @(wsl.exe --list --running --quiet) | % { $_.Trim() }; "
                        f"if ($r -contains '{self.vm}') {{ 'running' }} else {{ 'stopped' }}", 30)
        if out is None or out.returncode != 0:
            return None
        return out.stdout.strip().splitlines()[-1].strip() if out.stdout.strip() else None

    def machine(self):
        out = on_parent(self.g, "$o = Get-CimInstance Win32_OperatingSystem; $m = Get-CimInstance Win32_PerfFormattedData_PerfOS_Memory; "
                        "$c = (Get-CimInstance Win32_ComputerSystem).NumberOfLogicalProcessors; "
                        "\"$($o.TotalVisibleMemorySize * 1024) $($m.AvailableBytes) $c\"", 30)
        if out is None or out.returncode != 0:
            return None
        try:
            total, avail, cores = (int(x) for x in out.stdout.split()[-3:])
        except ValueError:
            return None
        return total, avail, cores

    def size(self, cpus, gb):
        lines = ["[wsl2]", "networkingMode=mirrored", f"memory={gb}GB", f"processors={cpus}", "swap=8GB",
                 "vmIdleTimeout=30000", "[general]", "instanceIdleTimeout=-1", "[experimental]",
                 "autoMemoryReclaim=gradual", "sparseVhd=true"]
        value = ",".join(f"'{x}'" for x in lines)
        return on_parent(self.g, f"Set-Content -Encoding ascii -Path \"$env:USERPROFILE\\.wslconfig\" -Value @({value})", 30)

    def start(self):
        return on_parent(self.g, f"Start-ScheduledTask '{self.TASK}'", 60)

    def stop(self):
        # (then the VM: the farm account's own, whatever its `vmIdleTimeout`)
        return on_parent(self.g, f"wsl.exe --terminate {self.vm}; wsl.exe --shutdown", 120)


class Gce:
    """A Google Compute Engine VM (a GPU one: billed while it runs), through this Mac's `gcloud`
    (`project`, `zone`, `vm` in its `guest`). Its size is its machine type's, fixed: nothing to
    size. Reached by ssh through Google's IAP tunnel (a ProxyCommand in ~/.ssh/config), so it needs
    no external address. gcloud's sign-in expires: then its state is unknown, and `gcloud auth
    login` (by the user) brings it back."""
    FIXED = True
    CLOUD = True
    GCLOUD = "PATH=/opt/homebrew/bin:/usr/local/bin:$PATH; gcloud --quiet --verbosity=error "
    STATES = {"RUNNING": "running", "TERMINATED": "stopped", "STOPPED": "stopped", "SUSPENDED": "stopped",
              "PROVISIONING": "starting", "STAGING": "starting", "STOPPING": "stopping", "SUSPENDING": "stopping"}

    def __init__(self, g):
        self.g, self.vm = g, g["vm"]
        self.where = f" --zone={shlex.quote(g['zone'])} --project={shlex.quote(g['project'])}"

    def state(self):
        out = on_parent(self.g, self.GCLOUD + f"compute instances describe {shlex.quote(self.vm)}{self.where} --format='value(status)'", 60)
        if out is None or out.returncode != 0:
            err = out.stderr if out is not None else ""
            self.error = ("gcloud's sign-in has expired: the user runs `gcloud auth login` in a terminal (nothing was started)"
                          if "auth login" in err else "gcloud did not answer: " + ((err.strip().splitlines() or ["no output"])[0])[:200])
            return None
        return self.STATES.get(out.stdout.strip(), "stopped")

    def machine(self):
        return 0, 0, self.g.get("cpus", 0)

    def prepare(self, hours):
        """The provider's own limits, set while it is stopped (they hold however it is started):
        stopped `hours` after a start, and never restarted on its own after a host's maintenance
        or failure (which would bill unseen). None, or why they could not be set."""
        out = on_parent(self.g, self.GCLOUD + f"compute instances describe {shlex.quote(self.vm)}{self.where} "
                        "--format='value(scheduling.maxRunDuration.seconds,scheduling.instanceTerminationAction,scheduling.automaticRestart)'", 60)
        if out is not None and out.returncode == 0 and out.stdout.split() == [str(int(hours * 3600)), "STOP", "False"]:
            return None
        out = on_parent(self.g, self.GCLOUD + f"compute instances set-scheduling {shlex.quote(self.vm)}{self.where} "
                        f"--max-run-duration={int(hours * 3600)}s --instance-termination-action=STOP --no-restart-on-failure", 120)
        return None if out is not None and out.returncode == 0 else ((out.stderr.strip().splitlines() or ["failed"])[-1] if out else "failed")

    def size(self, cpus, gb):
        return None

    def start(self):
        return on_parent(self.g, self.GCLOUD + f"compute instances start {shlex.quote(self.vm)}{self.where}", START_SECONDS)

    def stop(self):
        return on_parent(self.g, self.GCLOUD + f"compute instances stop {shlex.quote(self.vm)}{self.where}", 300)


class Ec2:
    """An Amazon EC2 instance (a GPU one: billed while it runs), through this Mac's `aws` (`region`,
    `vm` its instance id, and `profile` when not the default, in its `guest`). Its size is its
    instance type's, fixed. Reached by ssh through an EC2 Instance Connect Endpoint (a ProxyCommand in
    ~/.ssh/config, `aws ec2-instance-connect open-tunnel`), so it needs no open port. AWS's sign-in
    expires: then its state is unknown, and `aws login` (by the user) brings it back.

    EC2 has no limit on an on-demand instance's run as GCE's `max-run-duration` is, so `prepare` sets
    what the provider does hold, however it is started: an OS shutdown stops it (never terminates
    it), and a CloudWatch alarm stops it once its CPU has idled under 2% for 30 minutes (`IDLE_ALARM`;
    the alarm's EC2 action needs no role). The run's 4 hours are the farm's watcher's and the VM's own
    drop-dead switch's (`cloud-deadman`, which also powers off at `max_hours` of uptime)."""
    FIXED = True
    CLOUD = True
    AWS = "PATH=/opt/homebrew/bin:/usr/local/bin:$PATH; aws --no-cli-pager --output text "
    STATES = {"running": "running", "stopped": "stopped", "pending": "starting", "stopping": "stopping",
              "shutting-down": "stopping", "terminated": "stopped"}
    IDLE_ALARM = {"percent": 2, "minutes": 30}

    def __init__(self, g):
        self.g, self.vm = g, g["vm"]
        self.where = f" --region={shlex.quote(g['region'])}" + (f" --profile={shlex.quote(g['profile'])}" if g.get("profile") else "")

    def aws(self, args, timeout=60):
        return on_parent(self.g, self.AWS + args + self.where, timeout)

    def failed(self, out):
        err = out.stderr if out is not None else ""
        if any(s in err for s in ("ExpiredToken", "expired", "Unable to locate credentials", "aws login", "sso login")):
            return "AWS's sign-in has expired: the user runs `aws login` in a terminal (nothing was started)"
        return "aws did not answer: " + ((err.strip().splitlines() or ["no output"])[-1])[:200]

    def state(self):
        out = self.aws(f"ec2 describe-instances --instance-ids {shlex.quote(self.vm)} --query 'Reservations[0].Instances[0].State.Name'")
        if out is None or out.returncode != 0:
            self.error = self.failed(out)
            return None
        s = out.stdout.strip()
        if s == "terminated":
            self.error = "the instance was terminated: a new one is needed"
        return self.STATES.get(s, "stopped")

    def machine(self):
        return 0, 0, self.g.get("cpus", 0)

    def prepare(self, hours):
        """What the provider holds, set while it is stopped: an OS shutdown stops it, and its idle
        alarm stops it. None, or why they could not be set."""
        vm = shlex.quote(self.vm)
        out = self.aws(f"ec2 modify-instance-attribute --instance-id {vm} --instance-initiated-shutdown-behavior Value=stop")
        if out is None or out.returncode != 0:
            return self.failed(out)
        a = self.IDLE_ALARM
        out = self.aws(f"cloudwatch put-metric-alarm --alarm-name {shlex.quote('rerail-farm-idle-' + self.vm)} "
                       "--namespace AWS/EC2 --metric-name CPUUtilization --statistic Average --period 300 "
                       f"--evaluation-periods {a['minutes'] // 5} --threshold {a['percent']} --comparison-operator LessThanThreshold "
                       f"--treat-missing-data notBreaching --dimensions Name=InstanceId,Value={vm} "
                       f"--alarm-actions arn:aws:automate:{shlex.quote(self.g['region'])}:ec2:stop")
        return None if out is not None and out.returncode == 0 else self.failed(out)

    def size(self, cpus, gb):
        return None

    def start(self):
        vm = shlex.quote(self.vm)
        out = self.aws(f"ec2 start-instances --instance-ids {vm}")
        if out is None or out.returncode != 0:
            return out
        return self.aws(f"ec2 wait instance-running --instance-ids {vm}", START_SECONDS)

    def stop(self):
        vm = shlex.quote(self.vm)
        out = self.aws(f"ec2 stop-instances --instance-ids {vm}")
        if out is None or out.returncode != 0:
            return out
        return self.aws(f"ec2 wait instance-stopped --instance-ids {vm}", 300)


KINDS = {"lima": Lima, "orb": Orb, "parallels": Parallels, "wsl": Wsl, "gce": Gce, "ec2": Ec2}


def kind(g):
    return KINDS[g["kind"]](g)


def size(g, machine):
    """(cpus, GB) for a guest starting on a machine with `machine` (total, available, cores), or
    (None, why). Its CPUs: all the machine's (a VM's idle vCPUs take nothing; the scheduler shares
    busy ones), half on this Mac. Its memory: its share of the machine's (`memory_fraction`, or
    `memory_gb`), never more than the machine has available less RESERVE_GB."""
    total, avail, cores = machine
    cpus = g.get("cpus") or (max(2, cores // 2) if g["on"] == "local" else cores)
    want = g["memory_gb"] * GB if g.get("memory_gb") else g.get("memory_fraction", LOCAL_FRACTION if g["on"] == "local" else FRACTION) * total
    gb = int(min(want, avail - RESERVE_GB * GB) // GB)
    if gb < MIN_GB:
        return None, f"its machine has {avail / GB:.1f} GB available, under {MIN_GB + RESERVE_GB} GB"
    return cpus, gb


# ---- cloud cost: a ledger, budgets, a drop-dead switch, and the user told

CLOUD = {"budget_day_usd": 20, "budget_month_usd": 200, "max_hours": 4, "deadman_minutes": 30}
HEARTBEAT = "/var/tmp/rerail-farm-heartbeat"


def cloud_limits(g=None):
    """The configuration's `cloud` limits over CLOUD's defaults; for a cloud guest `g`, its provider's
    own (`cloud.providers.<kind>`: "ec2", "gce") over those. Each provider's budget is its own: an
    AWS lease's spend never refuses a GCE start (2026-12-02)."""
    c = dict(farm.config().get("cloud") or {})
    providers = c.pop("providers", None) or {}
    out = dict(CLOUD, **c)
    if g:
        out.update(providers.get(g.get("kind")) or {})
    return out


def provider(name):
    """The cloud provider (its guest's kind) of guest `name`, or None (not a cloud guest, or gone
    from the configuration: its ledger lines then count for no provider's budget)."""
    for h in farm.hosts():
        g = h.get("guest")
        if h["name"] == name and is_cloud(g):
            return g["kind"]
    return None


def providers():
    """The cloud providers the configuration has guests of."""
    return sorted({h["guest"]["kind"] for h in farm.hosts() if is_cloud(h.get("guest"))})


def is_cloud(g):
    return bool(g) and getattr(KINDS.get(g.get("kind")), "CLOUD", False)


def ledger(event, name, rate):
    """One line of the cloud ledger (`guests/cost.jsonl`): a cloud guest seen to start or stop."""
    with open(farm.state("guests", "cost.jsonl"), "a") as f:
        f.write(json.dumps({"t": round(time.time(), 1), "guest": name, "event": event, "rate": rate}) + "\n")


def spend(since, now=None):
    """US$ the cloud guests ran up since `since` (a time), by the ledger: each start to its stop (to
    now for one running), at its rate then. {guest: usd}."""
    now = now or time.time()
    out, open_ = {}, {}
    try:
        lines = open(farm.state("guests", "cost.jsonl")).read().splitlines()
    except OSError:
        lines = []
    for line in lines:
        try:
            e = json.loads(line)
        except ValueError:
            continue
        if e["event"] == "start":
            open_.setdefault(e["guest"], (e["t"], e.get("rate") or 0))
        elif e["event"] == "stop" and e["guest"] in open_:
            t0, rate = open_.pop(e["guest"])
            out[e["guest"]] = out.get(e["guest"], 0) + rate * max(0, e["t"] - max(t0, since)) / 3600
    for name, (t0, rate) in open_.items():
        out[name] = out.get(name, 0) + rate * max(0, now - max(t0, since)) / 3600
    return out


def day_start():
    t = time.localtime()
    return time.mktime((t.tm_year, t.tm_mon, t.tm_mday, 0, 0, 0, 0, 0, -1))


def month_start():
    t = time.localtime()
    return time.mktime((t.tm_year, t.tm_mon, 1, 0, 0, 0, 0, 0, -1))


def budget(g=None):
    """For cloud guest `g`, its provider's: {"provider", "day": spent, "month": spent, "day_limit",
    "month_limit", "over": why or None}. Without one, the whole cloud's: the sums, "over" when a
    provider is, and each provider's in "providers"."""
    if g is None:
        each = {p: budget({"kind": p}) for p in providers()}
        over = "; ".join(f"{p}: {b['over']}" for p, b in each.items() if b["over"]) or None
        return {"day": round(sum(b["day"] for b in each.values()), 2), "month": round(sum(b["month"] for b in each.values()), 2),
                "day_limit": sum(b["day_limit"] for b in each.values()), "month_limit": sum(b["month_limit"] for b in each.values()),
                "over": over, "providers": each}
    kind_ = g["kind"]
    lim = cloud_limits(g)
    mine = lambda spent: sum(v for n, v in spent.items() if provider(n) == kind_)  # noqa: E731
    day, month = mine(spend(day_start())), mine(spend(month_start()))
    over = (f"US${day:.2f} spent on {kind_} today, its day's budget is US${lim['budget_day_usd']}" if day >= lim["budget_day_usd"] else
            f"US${month:.2f} spent on {kind_} this month, its month's budget is US${lim['budget_month_usd']}" if month >= lim["budget_month_usd"] else None)
    return {"provider": kind_, "day": round(day, 2), "month": round(month, 2), "day_limit": lim["budget_day_usd"],
            "month_limit": lim["budget_month_usd"], "over": over}


def notify(message):
    """Said where the user sees it: a notification on this Mac, and the guests' log."""
    log("notified: " + message)
    try:
        subprocess.run(["osascript", "-e", f"display notification {json.dumps(message)} with title \"Rerail farm: cloud\""],
                       timeout=10, capture_output=True)
    except (OSError, subprocess.TimeoutExpired):
        pass


# An NVIDIA cloud guest's performance counters, open to its user (ncu, nsys: ERR_NVGPUCTRPERM
# otherwise), set at each start as root: the driver's option, and the driver loaded again with it when
# it runs without (nothing uses the GPU yet at a start). Never fails the start.
GPU_COUNTERS = (
    "if [ -d /proc/driver/nvidia ] || command -v nvidia-smi >/dev/null 2>&1; then\n"
    "  echo 'options nvidia NVreg_RestrictProfilingToAdminUsers=0' > /etc/modprobe.d/rerail-gpu-counters.conf\n"
    # (nvidia-persistenced holds the device always: stopped first, so only another user keeps the
    # driver loaded, and started again either way)
    "  if grep -q 'RmProfilingAdminOnly: 1' /proc/driver/nvidia/params 2>/dev/null; then\n"
    "    systemctl stop nvidia-persistenced >/dev/null 2>&1\n"
    "    if ! fuser -s /dev/nvidia* 2>/dev/null; then\n"
    "      modprobe -r nvidia_uvm nvidia_drm nvidia_modeset nvidia >/dev/null 2>&1\n"
    "      modprobe nvidia >/dev/null 2>&1; modprobe nvidia_uvm >/dev/null 2>&1\n"
    "    fi\n"
    "    systemctl start nvidia-persistenced >/dev/null 2>&1\n"
    "  fi\n"
    "fi\n")


def arm(base, g):
    """The VM's own drop-dead switch (cloud-deadman), installed and armed, and the heartbeat
    touched: None, or why it could not be."""
    minutes = int(cloud_limits(g)["deadman_minutes"])
    most = int(cloud_limits(g)["max_hours"] * 60)
    script = open(os.path.join(HERE, "cloud-deadman")).read()
    unit = ("[Unit]\nDescription=Rerail farm: power off when the farm is gone\n[Service]\nType=oneshot\n"
            f"ExecStart=/usr/local/sbin/rerail-farm-deadman {minutes} {most}\n")
    timer = "[Unit]\nDescription=Rerail farm drop-dead check\n[Timer]\nOnBootSec=1min\nOnUnitActiveSec=1min\n[Install]\nWantedBy=timers.target\n"
    cmd = (f"touch {HEARTBEAT} && sudo -n sh -c " + shlex.quote(
        f"cat > /usr/local/sbin/rerail-farm-deadman <<'DEADMAN'\n{script}DEADMAN\n"
        "chmod 755 /usr/local/sbin/rerail-farm-deadman\n"
        f"printf %s {shlex.quote(unit)} > /etc/systemd/system/rerail-farm-deadman.service\n"
        f"printf %s {shlex.quote(timer)} > /etc/systemd/system/rerail-farm-deadman.timer\n"
        "systemctl daemon-reload && systemctl enable --now rerail-farm-deadman.timer >/dev/null 2>&1\n"
        + GPU_COUNTERS +
        "systemctl is-active rerail-farm-deadman.timer"))
    try:
        out = subprocess.run(farm.ssh(base["name"], cmd, "health"), capture_output=True, text=True, timeout=60)
    except subprocess.TimeoutExpired:
        return "timed out"
    return None if out.returncode == 0 and "active" in out.stdout else (out.stderr.strip()[-200:] or out.stdout.strip()[-200:] or "failed")


def beat(base):
    """The heartbeat the VM's drop-dead switch reads, touched (the watcher, every minute)."""
    try:
        return subprocess.run(farm.ssh(base["name"], f"touch {HEARTBEAT}", "health"), capture_output=True, timeout=30).returncode == 0
    except subprocess.TimeoutExpired:
        return False


# ---- what the guest is doing

def lock_paths(base):
    """Every lock the farm holds while it uses `base`'s guest: its machine's test slots, the compile
    slots of it and of each host on it, and its copies of the checkouts (a Relax session holds one)."""
    names = [base["name"]] + [h["name"] for h in farm.hosts() if h.get("shares") == base["name"]]
    paths = list(farm.test_slot_paths(base["name"], base))
    for n in names:
        paths += glob.glob(os.path.join(farm.STATE, "slots", f"{n}.*"))
    paths += glob.glob(os.path.join(farm.STATE, "tests", f"{base['name']}.*.tree"))
    return paths


class Held:
    """A lock taken as `farm.Lock` takes it (the watcher's looks leave its time alone)."""
    def __init__(self, path):
        self.f = open(path, "a+")
        try:
            fcntl.flock(self.f, fcntl.LOCK_EX | fcntl.LOCK_NB)
            self.held = True
        except BlockingIOError:
            self.held = False

    def release(self):
        self.f.close()


def take_all(base):
    """Every lock of `lock_paths`, held (the guest is idle: nothing can start on it while they are),
    or None (something runs there) with the ones taken released."""
    held = []
    for p in lock_paths(base):
        lock = Held(p)
        if not lock.held:
            lock.release()
            for h in held:
                h.release()
            return None
        held.append(lock)
    return held


def last_taken(base):
    """When the farm last took one of `base`'s slots for a job (`farm.Lock.used` stamps its time), or
    sent a checkout's tree there: a job that started and ended between two of the watcher's looks."""
    times = []
    for p in lock_paths(base):
        try:
            times.append(os.stat(p).st_mtime)
        except OSError:
            pass
    return max(times, default=0)


# ---- start, stop, watch

def start(name, why="a command needs it"):
    """Starts guest `name` (sized first) and waits until it answers ssh. Run detached by
    `request_start`; one start or stop of a guest at a time (its `.lock`)."""
    host = farm.entry(name)
    base, g = spec(host)
    if g is None:
        return f"{name} is no guest"
    lock = farm.Lock(path(base["name"]) + ".lock", blocking=False)
    if not lock.held:
        lock.release()
        return "being started or stopped already"
    try:
        k = kind(g)
        now_state = k.state()
        if now_state is None:
            why = getattr(k, "error", None) or "its machine did not answer"
            update(base["name"], state="unknown", why=why, checked=time.time())
            return why
        if now_state == "running":
            update(base["name"], state="running", since=record(base["name"]).get("since") or time.time(),
                   last_busy=time.time(), why=None, checked=time.time())
            return None
        machine = k.machine()
        if machine is None:
            update(base["name"], state="stopped", why="its machine did not answer", failed_at=time.time())
            return "its machine did not answer"
        cpus, gb = (g.get("cpus"), g.get("memory_gb")) if getattr(k, "FIXED", False) else size(g, machine)
        if cpus is None and not getattr(k, "FIXED", False):
            update(base["name"], state="stopped", why=gb, failed_at=time.time())
            return gb
        cloud = is_cloud(g)
        if cloud:
            b = budget(g)
            if b["over"]:
                update(base["name"], state="stopped", why="not started: " + b["over"], failed_at=time.time())
                notify(f"{base['name']} not started: {b['over']}")
                return b["over"]
            hours = cloud_limits(g)["max_hours"]
            why_not = k.prepare(hours)
            if why_not:
                update(base["name"], state="stopped", why=f"not started: its stop after {hours} h could not be set ({why_not})", failed_at=time.time())
                return why_not
        started = time.time()
        # `ours`: the farm started it, so the watcher may stop it (one started by hand is left alone).
        update(base["name"], state="starting", cpus=cpus, memory_gb=gb, since=started, why=why, ours=True,
               machine_gb=round(machine[0] / GB, 1), checked=started)
        k.size(cpus, gb)
        out = k.start()
        started_cmd = round(time.time() - started)
        if cloud:
            ledger("start", base["name"], g.get("cost_per_hour", 0))
        while time.time() - started < START_SECONDS:
            try:
                if subprocess.run(farm.ssh(base["name"], "true", "health"), capture_output=True, timeout=10).returncode == 0:
                    break
            except subprocess.TimeoutExpired:
                pass
            time.sleep(3)
        else:
            err = (out.stderr.strip().splitlines() or [""])[-1] if out is not None else "timed out"
            update(base["name"], state="stopped", why=f"did not come up in {START_SECONDS} s ({err})", failed_at=time.time())
            k.stop()
            if cloud:
                ledger("stop", base["name"], g.get("cost_per_hour", 0))
                notify(f"{base['name']} did not come up, and was stopped")
            return "did not come up"
        # Provisioned as every Linux host is, before it takes a command (farm 75): a guest stopped at
        # `setup`, or made after it, had no toolchain target or compile cache until a `setup` found it running.
        if farm.host_os(base) == "linux":
            import provision
            p0 = time.time()
            ok, lines = provision.provision(base["name"])
            log(f"{base['name']}: provisioned in {round(time.time() - p0)} s: " + ("; ".join(lines) or "nothing to do"))
            if not ok:
                notify(f"{base['name']} is not fully provisioned: " + "; ".join(l for l in lines if l.startswith(("FAILED", "MISSING"))))
        now = time.time()
        update(base["name"], state="running", since=now, last_busy=now, boot_s=round(now - started), why=None, checked=now)
        if cloud:
            armed = arm(base, g)
            b = budget(g)
            notify(f"{base['name']} started ({why}): US${g.get('cost_per_hour', 0)}/h; stops when idle "
                   f"{g.get('idle_minutes', IDLE_MINUTES)} min, and at {cloud_limits(g)['max_hours']} h whatever. "
                   f"Today US${b['day']} of US${b['day_limit']}."
                   + ("" if armed is None else f" ITS DROP-DEAD SWITCH IS NOT ARMED: {armed}"))
        log(f"{base['name']}: guest started on {g['on']} ({cpus} CPUs, {gb} GB) in {round(now - started)} s"
            f" (its start command {started_cmd} s, then ssh)")
    finally:
        lock.release()
    # Probed now, it and the hosts on it (a Windows side): an older probe's failure from while it
    # was stopped would otherwise hold them back until its back-off ends.
    for h in [base] + [h for h in farm.hosts() if h.get("shares") == base["name"]]:
        farm.health(h, fresh=True)
    return None


def request_start(host):
    """Starts `host`'s guest in the background, unless it runs, is starting, or failed to start in
    the last RETRY_SECONDS. True when it is (now) on its way up."""
    base, g = spec(host)
    if g is None:
        return False
    r = record(base["name"])
    if r.get("state") in ("running", "starting"):
        return True
    if time.time() - r.get("failed_at", 0) < RETRY_SECONDS:
        return False
    subprocess.Popen([sys.executable, os.path.join(HERE, "guests"), "start", base["name"]], start_new_session=True,
                     stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=open(farm.state("guests", "start.err"), "a"))
    update(base["name"], state="starting", since=time.time(), why="a command needs it")
    return True


def stop(name, why):
    """Stops guest `name` if nothing of the farm's runs there: it holds every lock meanwhile."""
    base, g = spec(farm.entry(name))
    if g is None:
        return f"{name} is no guest"
    lock = farm.Lock(path(base["name"]) + ".lock", blocking=False)
    if not lock.held:
        lock.release()
        return "being started or stopped already"
    held = take_all(base)
    if held is None:
        lock.release()
        return "in use"
    try:
        update(base["name"], state="stopping", why=why)
        # Its idle work told (farm 76): at most a few seconds, never waited on beyond that.
        import idle
        for h in [base] + [h for h in farm.hosts() if h.get("shares") == base["name"] and farm.host_os(h) != "windows"]:
            idle.shutdown_notice(h["name"])
        kind(g).stop()
        # Its ssh connections end with it: one kept open to a VM that is gone held a later start's
        # first connections back.
        for h in [base] + [h for h in farm.hosts() if h.get("shares") == base["name"]]:
            farm.close_masters(h["name"])
        update(base["name"], state="stopped", since=time.time(), why=why, checked=time.time(), ours=None)
        log(f"{base['name']}: guest stopped ({why})")
        if is_cloud(g):
            ledger("stop", base["name"], g.get("cost_per_hour", 0))
            notify(f"{base['name']} stopped ({why}); today US${budget(g)['day']}")
    finally:
        for h in held:
            h.release()
        lock.release()
    return None


def watch_once():
    now = time.time()
    for base in guests():
        g, name = base["guest"], base["name"]
        lock = farm.Lock(path(name) + ".lock", blocking=False)
        if not lock.held:  # a start or stop runs
            lock.release()
            continue
        lock.release()
        actual = kind(g).state()
        r = record(name)
        if actual is None:
            update(name, checked=now, reachable=False)
            continue
        cloud = is_cloud(g)
        if actual != "running":
            if cloud and r.get("state") == "running":
                # Stopped without the farm (by hand, its own limit, its drop-dead switch): the ledger closes.
                ledger("stop", name, g.get("cost_per_hour", 0))
                notify(f"{name} is stopped (not by the farm: by hand, or its own limits)")
            if r.get("state") != "stopped" or r.get("reachable") is False:
                update(name, state="stopped", since=r.get("since") if r.get("state") == "stopped" else now,
                       checked=now, reachable=True)
            else:
                update(name, checked=now)
            continue
        if r.get("state") != "running":
            # Up without the farm's start (by hand, or another tool's): not the farm's to stop.
            ours = r.get("state") == "starting" and r.get("ours") is not False
            r = update(name, state="running", since=now, last_busy=now, why=None if ours else "started outside the farm: left to whoever did",
                       ours=ours)
            if cloud and not ours:
                ledger("start", name, g.get("cost_per_hour", 0))
                notify(f"{name} is running, started outside the farm: US${g.get('cost_per_hour', 0)}/h until it is stopped "
                       f"(its own limit stops it {cloud_limits(g)['max_hours']} h after its start)")
        if cloud:
            # Its drop-dead switch hears the farm; and the farm keeps to its budget and its hours.
            beat(base)
            b = budget(g)
            hours = (now - (r.get("since") or now)) / 3600
            if b["over"] and r.get("ours") is not False:
                stop(name, "over budget: " + b["over"])
                continue
            if b["over"] and time.time() - r.get("told_over", 0) > 3600:
                update(name, told_over=time.time())
                notify(f"{name} runs over budget ({b['over']}), started outside the farm: stop it, or it stops at its own limit")
            if hours >= cloud_limits(g)["max_hours"]:
                stop(name, f"ran {hours:.1f} h, the limit is {cloud_limits(g)['max_hours']} h")
                continue
        held = take_all(base)
        busy = held is None
        for h in held or []:
            h.release()
        last = now if busy else max(r.get("last_busy") or 0, r.get("since") or 0, last_taken(base))
        idle = now - last
        limit = 60 * g.get("idle_minutes", IDLE_MINUTES)
        update(name, last_busy=last, busy=busy, checked=now, reachable=True, stop_at=None if busy else last + limit)
        if r.get("ours") is False:
            update(name, stop_at=None)
        elif not busy and idle >= limit:
            stop(name, f"idle {round(idle / 60)} min")


def watch():
    placing = None
    while True:
        # Idle work placed (farm 76) in a thread of its own: its ssh calls never hold a guest's stop back.
        if placing is None or not placing.is_alive():
            import idle
            placing = threading.Thread(target=idle.place_logged, daemon=True)
            placing.start()
        try:
            watch_once()
        except Exception as e:  # noqa: BLE001 (the watcher keeps going)
            log(f"watch: {type(e).__name__}: {e}")
        time.sleep(WATCH_SECONDS)
