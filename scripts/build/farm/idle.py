"""Idle work (farm 76; README, "Idle work"): a command a worktree registers once, which the farm runs
on every host it fits while that host is up, in what the host's other work leaves: at the lowest
priority the system has, frozen while memory is short, stopped on a lease, on battery, when starved,
and told (never waited for) before its host shuts down. The rules run on each host (farm-agent's
`idle_run`); this side registers jobs, places them (`place_once`, from the guests' watcher every
minute), and brings their results here (`pull`).

A job runs from its own copy of its checkout's commit on GitHub, fetched on the host: never this
checkout's live copy there (another command's), and nothing over this Mac's link but the request.
"""
import json
import os
import re
import shlex
import subprocess
import sys
import tarfile
import threading
import time

sys.path.insert(0, os.path.dirname(os.path.realpath(__file__)))
import farm  # noqa: E402

RESULTS = os.path.expanduser("~/.local/state/rerail-farm/idle")
PULL_SECONDS = 300
SYNC_TIMEOUT = 60


def jobs():
    d = os.path.dirname(farm.state("idle", "jobs", "x"))
    out = []
    for f in sorted(os.listdir(d)):
        if f.endswith(".json"):
            j = farm.read_json(os.path.join(d, f), None)
            if j:
                out.append(j)
    return out


def job_path(name):
    return farm.state("idle", "jobs", f"{name}.json")


def git(checkout, *args):
    r = subprocess.run(["git", "-C", checkout, *args], capture_output=True, text=True)
    return r.stdout.strip() if r.returncode == 0 else ""


def github_url(checkout):
    url = git(checkout, "remote", "get-url", "origin")
    m = re.match(r"(?:git@github\.com:|ssh://git@github\.com/|https://github\.com/)([^/]+/[^/]+?)(?:\.git)?/?$", url)
    return f"https://github.com/{m.group(1)}" if m else None


def pushed_commit(checkout):
    """The newest commit of `checkout`'s HEAD that GitHub has: HEAD when pushed, else where it left
    its upstream (or origin's main)."""
    for upstream in ("@{upstream}", "origin/HEAD", "origin/main"):
        base = git(checkout, "merge-base", "HEAD", upstream)
        if base:
            return base
    return None


def commit_of(j):
    return pushed_commit(j["checkout"]) if j.get("follow") else j["commit"]


def fits(j, host):
    """Why `host` cannot take job `j`, or None."""
    if not host.get("enabled", True) or not host.get("tests", True):
        return "not used"
    if j.get("only") and host["name"] not in j["only"]:
        return "not named (--only)"
    if host.get("idle_work") is False:
        return "no idle work there (its entry)"
    os_ = farm.host_os(host)
    if os_ == "windows":
        return "Windows"
    if os_ not in j["os"]:
        return f"{os_}, not {'/'.join(j['os'])}"
    if j.get("arch"):
        arch = farm.host_arch(host)
        if arch and farm.ARCHES.get(arch, arch) != j["arch"]:
            return f"{arch}, not {j['arch']}"
    gb = farm.host_memory_gb(host)
    if gb and gb < j.get("memory_gb", 2) + 4:
        return f"{gb} GB, needs {j.get('memory_gb', 2) + 4}"
    return None


def host_up(host):
    """Whether `host` runs now and is usable (its health, probed at most every few minutes): idle
    work never starts a guest."""
    import guest
    base, g = guest.spec(host)
    if g and guest.record(base["name"]).get("state") != "running":
        return False
    return bool(farm.health(host).get("ok"))


def plan():
    """{host name: (job or None, why)}: which job each host should run now, and for each host where
    none runs, why. One job a host; jobs spread over hosts, rotated hourly where there are more."""
    js = jobs()
    out = {}
    counts = {j["name"]: 0 for j in js}
    hour = int(time.time() // 3600)
    for i, host in enumerate(h for h in farm.hosts() if farm.host_os(h) != "windows"):
        if farm.lease(host):
            out[host["name"]] = (None, "leased")
            continue
        if not host_up(host):
            out[host["name"]] = (None, "not up")
            continue
        cands = [j for j in js if fits(j, host) is None and (not j.get("hosts") or counts[j["name"]] < j["hosts"])]
        if not cands:
            out[host["name"]] = (None, "no job fits")
            continue
        cands.sort(key=lambda j: counts[j["name"]])
        least = [j for j in cands if counts[j["name"]] == counts[cands[0]["name"]]]
        j = least[(hour + i) % len(least)]
        counts[j["name"]] += 1
        out[host["name"]] = (j, None)
    return out


def spec_of(j, host, commit):
    return {"url": j["url"], "commit": commit, "dir": j.get("dir", ""), "argv": j["argv"], "env": j.get("env", {}),
            "memory_gb": j.get("memory_gb", 2), "min_free_gb": farm.config().get("min_free_gb", 40),
            "host_tool": farm.host_tool_text(), "basedirs": sorted(farm.basedirs()), "verbatim": farm.VERBATIM,
            "cache_port": farm.HOST_CACHE_PORT, "cache_gb": host.get("cache_gb", farm.HOST_CACHE_GB)}


def agent_text():
    return open(os.path.join(os.path.dirname(os.path.realpath(__file__)), "farm-agent")).read()


def compress(job):
    import base64, zlib
    return {k: "z:" + base64.b64encode(zlib.compress(v.encode(), 9)).decode() if k == "agent" else v for k, v in job.items()}


def sync(host_name, entries, timeout=SYNC_TIMEOUT):
    """`farm-agent idle-sync` on the host: its jobs' states, or None when not reached."""
    try:
        out = subprocess.run(farm.ssh(host_name, farm.on_host("farm-agent") + " idle-sync", "health"),
                             input=farm.on_host_input("farm-agent", compress({"jobs": entries, "agent": agent_text()})),
                             capture_output=True, timeout=timeout)
        return json.loads(out.stdout.decode(errors="replace").strip().splitlines()[-1]) if out.returncode == 0 else None
    except (subprocess.TimeoutExpired, ValueError, IndexError):
        return None


def states_path():
    return farm.state("idle", "hosts.json")


def place_once():
    """The watcher's minute: each host told what to run (or hold), its jobs' states kept here, and
    each running job's results pulled every PULL_SECONDS."""
    js = {j["name"]: j for j in jobs()}
    commits = {n: commit_of(j) for n, j in js.items()}
    known = farm.read_json(states_path(), {})
    p = plan()
    lock = threading.Lock()

    def one(name, job, why):
        host = farm.entry(name)
        had = known.get(name, {}).get("jobs", {})
        entries = []
        for n, j in js.items():
            if job is not None and n == job["name"] and commits[n]:
                entries.append({"name": n, "want": "run", "spec": spec_of(j, host, commits[n])})
            elif n in had:
                entries.append({"name": n, "want": "hold", "why": why or "another job's turn here"})
        for n in had:
            if n not in js:
                entries.append({"name": n, "want": "gone", "why": "unregistered", "gone_at": time.time()})
        if not entries:
            return
        got = sync(name, entries)
        with lock:
            if got is not None:
                known[name] = {"jobs": got, "at": time.time()}
        if got and job is not None:
            last = farm.read_json(farm.state("idle", "pulled", f"{job['name']}.{name}.json"), {})
            if time.time() - last.get("at", 0) >= PULL_SECONDS:
                pull_one(job["name"], name)

    threads = []
    for name, (job, why) in p.items():
        if job is None and not known.get(name, {}).get("jobs"):
            continue
        if job is None and why == "not up":
            continue  # a stopped host's job stopped with it; told when it is up again
        t = threading.Thread(target=one, args=(name, job, why), daemon=True)
        t.start()
        threads.append(t)
    for t in threads:
        t.join(SYNC_TIMEOUT + PULL_SECONDS)
    farm.write_json(states_path(), known)


def pull_one(name, host_name):
    """The job's new results on the host, into RESULTS/NAME/HOST: files written since the last pull."""
    mark = farm.state("idle", "pulled", f"{name}.{host_name}.json")
    last = farm.read_json(mark, {})
    dest = os.path.join(RESULTS, name, host_name)
    os.makedirs(dest, exist_ok=True)
    since, newest, n = last.get("since", 0.0), last.get("since", 0.0), 0
    try:
        proc = subprocess.Popen(farm.ssh(host_name, farm.on_host("farm-agent") + f" idle-pull {shlex.quote(name)} {since!r}", "health"),
                                stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL)
        proc.stdin.write(farm.on_host_input("farm-agent"))
        proc.stdin.close()
        with tarfile.open(fileobj=proc.stdout, mode="r|") as t:
            for m in t:
                p = os.path.realpath(os.path.join(dest, m.name))
                if not p.startswith(os.path.realpath(dest) + os.sep) or not m.isfile():
                    continue
                os.makedirs(os.path.dirname(p), exist_ok=True)
                with open(p + ".tmp", "wb") as f:
                    f.write(t.extractfile(m).read())
                os.replace(p + ".tmp", p)
                newest, n = max(newest, m.mtime), n + 1
        proc.wait(timeout=600)
    except (OSError, tarfile.TarError, subprocess.TimeoutExpired):
        return None
    farm.write_json(mark, {"at": time.time(), "since": newest, "files": n})
    return n


def push(name, directory):
    """Sends `directory`'s files to the job's `in/` on every host that has it: (host, files) each."""
    import io
    known = farm.read_json(states_path(), {})
    buf = io.BytesIO()
    with tarfile.open(fileobj=buf, mode="w", format=tarfile.PAX_FORMAT) as t:
        t.add(directory, ".")
    data = buf.getvalue()
    done = []
    for host_name, k in known.items():
        if name not in k.get("jobs", {}):
            continue
        try:
            out = subprocess.run(farm.ssh(host_name, farm.on_host("farm-agent") + f" idle-push {shlex.quote(name)}", "health"),
                                 input=farm.on_host_input("farm-agent") + data, capture_output=True, timeout=1800)
            done.append((host_name, json.loads(out.stdout.decode().strip().splitlines()[-1])["files"] if out.returncode == 0 else None))
        except (subprocess.TimeoutExpired, ValueError, IndexError):
            done.append((host_name, None))
    return done


def hold_now(host_name, why):
    """A lease taken: the host's idle jobs held at once, in the background (the watcher's next minute
    would too)."""
    known = farm.read_json(states_path(), {})
    names = list(known.get(host_name, {}).get("jobs", {}))
    if not names:
        return
    job = compress({"jobs": [{"name": n, "want": "hold", "why": why} for n in names], "agent": agent_text()})
    try:
        p = subprocess.Popen(farm.ssh(host_name, farm.on_host("farm-agent") + " idle-sync", "health"), stdin=subprocess.PIPE,
                             stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, start_new_session=True)
        p.stdin.write(farm.on_host_input("farm-agent", job))
        p.stdin.close()
    except OSError:
        pass


def shutdown_notice(host_name, wait=5):
    """The host is about to stop: its idle jobs told (farm-agent `idle-shutdown`). Waits at most
    `wait` seconds and never fails: the stop goes ahead whatever happens here."""
    try:
        p = subprocess.Popen(farm.ssh(host_name, farm.on_host("farm-agent") + " idle-shutdown", "health"), stdin=subprocess.PIPE,
                             stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, start_new_session=True)
        p.stdin.write(farm.on_host_input("farm-agent"))
        p.stdin.close()
        p.wait(timeout=wait)
    except (OSError, subprocess.TimeoutExpired):
        pass


def place_logged():
    """`place_once` for the watcher: an error logged, never raised."""
    import guest
    try:
        if jobs() or any(k.get("jobs") for k in farm.read_json(states_path(), {}).values()):
            place_once()
    except Exception as e:  # noqa: BLE001 (the watcher keeps going)
        guest.log(f"idle: {type(e).__name__}: {e}")
