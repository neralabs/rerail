"""The farm's live mirror (README.md, "Live mirror"): each host keeps the files its compiles read on
its own disk, under its farm root (farm-agent), and gets only what changed, over one connection.

A daemon here (`serve`) holds a `farm-agent` per host over ssh. A compile that goes to a host asks
the daemon (`compile`, over a Unix socket): the daemon compares the files the compile may read
with what it has sent that host, sends the difference, then the compile, on the same ordered
stream. The agent writes the files before it reads the compile, so the compile sees them; its
outputs come back on the stream. One scan of a directory serves every compile that starts during
it. Every file the compile read (its dep-info) must be as it is here, or the caller compiles here.
"""
import hmac
import hashlib
import json
import os
import re
import secrets
import select
import socket
import struct
import subprocess
import sys
import threading
import time

import farm

SOCKET = farm.state("mirror.sock")
# The daemon's log (`mirror.log`): a line per job (its host, what it ran, what was sent, how long,
# its result, what came back), each connection, drop and late file, and the daemon's start and end.
# Rotated at LOG_BYTES, LOG_KEEP old ones kept (`mirror.log.1` the newest): at most 25 MB.
LOG_BYTES = 5 << 20
LOG_KEEP = 4
_log = None


def log(message):
    """A line in the daemon's log (and in RERAIL_FARM_LOG's, when set)."""
    global _log
    farm.log(message)
    try:
        if _log is None:
            import logging
            import logging.handlers
            _log = logging.getLogger("rerail-farm-mirror")
            _log.setLevel(logging.INFO)
            _log.propagate = False
            handler = logging.handlers.RotatingFileHandler(farm.state("mirror.log"), maxBytes=LOG_BYTES, backupCount=LOG_KEEP)
            handler.setFormatter(logging.Formatter("%(asctime)s %(process)d %(message)s", "%Y-%m-%d %H:%M:%S"))
            _log.addHandler(handler)
        _log.info(message)
    except OSError:
        pass  # never fail a compile over its log


def rotated(path):
    """`path` opened to append (an agent's stderr), its last LOG_BYTES moved to `path.1` first once
    it is over LOG_BYTES: the two stay under 2 × LOG_BYTES."""
    try:
        if os.path.getsize(path) > LOG_BYTES:
            with open(path, "rb") as f:
                f.seek(-LOG_BYTES, os.SEEK_END)
                tail = f.read()
            with open(path + ".1", "wb") as f:
                f.write(tail)
            os.unlink(path)
    except OSError:
        pass
    return open(path, "ab")
IDLE_SECONDS = 15 * 60
# How long a scan of a checkout's file list (git ls-files) is reused; a file added since is caught by
# the read check, and the compile then runs here.
LIST_SECONDS = 10


def send(f, header, payload=b""):
    data = json.dumps(dict(header, size=len(payload))).encode()
    f.write(struct.pack(">I", len(data)) + data + payload)
    f.flush()


def receive(f):
    head = f.read(4)
    if len(head) < 4:
        return None, None
    header = json.loads(f.read(struct.unpack(">I", head)[0]))
    size = header.get("size", 0)
    payload = f.read(size) if size else b""
    return header, payload


def staged(path, job_id):
    """Where a compile's output `path` waits until its caller takes it (`farm.run_mirror`)."""
    return f"{path}.farm-{os.getpid()}-{job_id}"


def stat(path):
    try:
        st = os.stat(path)
        return st.st_mtime_ns, st.st_size, st.st_mode
    except OSError:
        return None


class Host:
    """One host's agent: the files it has, and the compiles waiting on it."""

    def __init__(self, name, command=None, env=None):
        """`command` (a test's): runs the agent so instead of over ssh."""
        self.name = name
        self.proc = subprocess.Popen(command or farm.ssh(name, farm.on_host("farm-agent"), "mirror"),
                                     stdin=subprocess.PIPE, stdout=subprocess.PIPE, env=env,
                                     stderr=rotated(farm.state("mirror", f"{name}.err")))
        self.w, self.r = self.proc.stdin, self.proc.stdout
        if command is None:
            try:
                # The agent's text, first on its input (farm.on_host).
                self.w.write(farm.on_host_input("farm-agent"))
                self.w.flush()
            except OSError:
                pass  # ssh failed: the read below finds the stream closed
        self.transport = "ssh"
        through = farm.link_path(name).get("path", "")
        if through.startswith("via "):
            # Reached through another host (`connect --via`): the agent would connect back to that
            # host's address, not to here. ssh carries the stream.
            log(f"{name}: mirror over ssh: reached {through.replace('via', 'through')}")
        elif farm.config().get("tcp", True) and os.environ.get("RERAIL_FARM_TCP", "1") != "0":
            self.over_tcp()
        self.lock = threading.Lock()
        self.sent = {}
        # The crate directories of this machine's cargo registry that the host has the same (`same`).
        self.same = set()
        self.waiting = {}
        self.next_id = 0
        self.closed = False
        threading.Thread(target=self.read, daemon=True).start()

    def over_tcp(self):
        """Moves the stream off ssh onto a plain TCP connection the agent opens back to here, over
        the fast link (farm-agent). ssh then carries nothing but the lifeline. On any failure the
        stream stays on ssh."""
        listener = socket.socket(socket.AF_INET6, socket.SOCK_STREAM)
        try:
            listener.setsockopt(socket.IPPROTO_IPV6, socket.IPV6_V6ONLY, 0)
            listener.bind(("::", 0))
            listener.listen(1)
            token = secrets.token_hex(16)
            send(self.w, {"op": "tcp", "port": listener.getsockname()[1], "token": token})
            deadline = time.time() + 8
            while time.time() < deadline:
                ready, _, _ = select.select([listener, self.r], [], [], deadline - time.time())
                if self.r in ready:
                    header, _ = receive(self.r)  # the agent could not connect, or stopped
                    log(f"{self.name}: mirror over ssh: {(header or {}).get('why', 'the agent stopped')}")
                    return
                if listener in ready:
                    conn, peer = listener.accept()
                    conn.settimeout(5)
                    line = conn.makefile("rb").readline(64).strip()
                    if not hmac.compare_digest(line, token.encode()):
                        conn.close()  # not the agent: keep waiting for it
                        continue
                    conn.settimeout(None)
                    conn.setsockopt(socket.IPPROTO_TCP, socket.TCP_NODELAY, 1)
                    for opt in (socket.SO_SNDBUF, socket.SO_RCVBUF):
                        conn.setsockopt(socket.SOL_SOCKET, opt, 8 << 20)
                    conn.setsockopt(socket.SOL_SOCKET, socket.SO_KEEPALIVE, 1)
                    # A dead link is noticed in about 10 s, not macOS's default 2 hours.
                    # (TCP_KEEPALIVE, the idle time, is 0x10 on macOS; Python names it only on some builds.)
                    for opt, v in ((getattr(socket, "TCP_KEEPALIVE", 0x10), 4), (socket.TCP_KEEPINTVL, 2), (socket.TCP_KEEPCNT, 3)):
                        conn.setsockopt(socket.IPPROTO_TCP, opt, v)
                    self.sock = conn
                    self.w, self.r = conn.makefile("wb"), conn.makefile("rb")
                    self.transport = "tcp"
                    log(f"{self.name}: mirror over tcp")
                    return
            log(f"{self.name}: mirror over ssh: the agent did not connect back")
        except OSError as e:
            log(f"{self.name}: mirror over ssh: {e!r}")
        finally:
            listener.close()

    def alive(self):
        return not self.closed and self.proc.poll() is None

    def ask(self, header, timeout=farm.COMPILE_SECONDS):
        """Sends `header` with an id and waits for the agent's reply to it (None: none came)."""
        done = threading.Event()
        with self.lock:
            if self.closed:
                return None
            self.next_id += 1
            job_id = self.next_id
            self.waiting[job_id] = {"event": done, "result": None}
            send(self.w, dict(header, id=job_id))
        done.wait(timeout)
        waiting = self.waiting.pop(job_id, {})
        result = waiting.get("result")
        if result is not None and waiting.get("files"):
            result["staged"] = waiting["files"]
        else:
            if waiting.get("files"):
                log(f"{self.name}: job {job_id} got no reply in {timeout} s: removed its {len(waiting['files'])} staged outputs")
            for to in waiting.get("files", {}).values():
                try:
                    os.unlink(to)
                except OSError:
                    pass
        return result

    def stop(self):
        with self.lock:
            self.closed = True
        try:
            if self.transport == "tcp":
                self.sock.close()
            self.proc.kill()
        except OSError:
            pass

    def learn(self, paths):
        """What the host already has of `paths` (from an earlier connection), asked once a path."""
        unknown = [p for p in paths if p not in self.sent]
        if unknown:
            reply = self.ask({"op": "have", "paths": unknown}, timeout=60)
            for p, seen in zip(unknown, (reply or {}).get("seen") or []):
                self.sent[p] = seen

    def put(self, path, st):
        if self.sent.get(path) == list(st[:2]):
            return
        try:
            data = open(path, "rb").read()
        except OSError:
            return
        with self.lock:
            # Another compile's scan may have sent it meanwhile.
            if self.sent.get(path) == list(st[:2]):
                return
            send(self.w, {"op": "put", "path": path, "mtime_ns": st[0], "mode": st[2]}, data)
            self.sent[path] = list(st[:2])

    def run(self, job):
        return self.ask(dict(job, op="run"))

    def from_git(self, root, todo):
        """Has the host write `todo`'s files of the checkout `root` that are as they are in a commit on
        GitHub from that commit, fetched there (farm-agent's `git`), instead of sending them over a slow
        link. Marks those written as sent; the rest go as usual. Returns how many it wrote."""
        base = git_base(root)
        if base is None:
            return 0
        url, commit, blobs, changed = base
        stats, files = dict(todo), []
        for p, st in todo:
            rel = os.path.relpath(p, root)
            entry = blobs.get(rel)
            if entry and rel not in changed and entry[0] in ("100644", "100755"):
                files.append([p, entry[1], st[0], st[2]])
        if len(files) < GIT_MIN_FILES:
            return 0
        started = time.time()
        reply = self.ask({"op": "git", "url": url, "commit": commit, "files": files}, timeout=GIT_TIMEOUT)
        done = (reply or {}).get("done") or []
        with self.lock:
            for p in done:
                self.sent[p] = list(stats[p][:2])
        size = sum(stats[p][1] for p in done) >> 20
        log(f"{self.name}: {len(done)} of {len(files)} files ({size} MB) of {root} from GitHub at {commit[:10]} in "
            f"{time.time() - started:.1f} s" + (f"; {reply['why']}" if (reply or {}).get("why") else "" if reply else "; no reply"))
        return len(done)

    def prune(self, root, listed):
        """Removes from the host's copy of the checkout `root` the files the mirror wrote there that
        this machine no longer has: a file the checkout deleted (Q63), which the incremental sends
        never touch, and which a test reading every source file there found. `listed`: the paths
        just synced under `root`. Only a file missing here goes: one a compile sent that git
        ignores (a crate under the checkout's target) stays. Returns the paths removed."""
        reply = self.ask({"op": "unlisted", "root": root, "listed": listed}, timeout=120)
        gone = {p: s for p, s in ((reply or {}).get("files") or {}).items() if not os.path.lexists(p)}
        if not gone:
            return []
        reply = self.ask({"op": "remove", "root": root, "files": gone}, timeout=60)
        removed = (reply or {}).get("paths") or []
        for p in removed:
            self.sent.pop(p, None)
        return removed

    def has_same(self, directory):
        """Whether the host's own copy of `directory` (a crate of the cargo registry, at the same path
        there) is this machine's, file for file: then a compile reads it in place (farm-agent,
        `same`). Asked once a directory: the registry's crates never change."""
        if directory in self.same:
            return True
        files = {p: digest(p) for p in tree(directory)}
        reply = self.ask({"op": "same", "files": files}, timeout=60)
        if reply is not None and not reply.get("differ") and None not in files.values():
            self.same.add(directory)
            return True
        return False

    def read(self):
        while True:
            try:
                header, payload = receive(self.r)
            except (OSError, ValueError):
                header = None
            if header is None:
                with self.lock:
                    self.closed = True
                for waiting in self.waiting.values():
                    waiting["event"].set()
                return
            if header["op"] == "file":
                # Staged beside its place, never put there: the caller moves a compile's outputs in
                # once it has them all and the compile read what is here (`staged`, farm.run_mirror).
                # A file of a job no one waits for (the caller gave up and compiled here) is dropped:
                # put in place late, it would sit beside the newer outputs of another compile, an
                # `.rmeta` that is not its `.rlib`'s (Q377: E0463 above it).
                path = header["path"]
                waiting = self.waiting.get(header.get("id"))
                if waiting is None:
                    log(f"{self.name}: dropped {os.path.basename(path)}: its job {header.get('id')} is no longer waited on")
                    continue
                to = staged(path, header["id"])
                tmp = f"{to}.part"
                with open(tmp, "wb") as f:
                    f.write(payload)
                os.replace(tmp, to)
                waiting.setdefault("files", {})[path] = to
            elif header["op"] in ("done", "had", "same?", "unlisted!", "removed", "gitted"):
                waiting = self.waiting.get(header["id"])
                if waiting:
                    waiting["result"] = header
                    waiting["event"].set()


class Scans:
    """Directory scans, shared: a scan that began after a compile began serves it."""

    def __init__(self):
        self.lock = threading.Lock()
        self.done = {}
        self.locks = {}

    def files(self, key, since, make):
        with self.lock:
            lock = self.locks.setdefault(key, threading.Lock())
        with lock:
            began, files = self.done.get(key, (0, None))
            if files is not None and began >= since:
                return files
            began = time.time()
            files = make()
            self.done[key] = (began, files)
            return files


hosts = {}
hosts_lock = threading.Lock()
scans = Scans()
lists = {}
last_job = [time.time()]


def host(name):
    with hosts_lock:
        h = hosts.get(name)
        if h is None or not h.alive():
            h = hosts[name] = Host(name)
        return h


def drop(name, h, why=None):
    """Stops `h`, `name`'s agent; with `why`, the host is down for its back-off (`farm.mark_down`)."""
    with hosts_lock:
        if hosts.get(name) is h:
            del hosts[name]
    log(f"{name}: agent dropped" + (f": {why}" if why else ""))
    h.stop()
    if why:
        farm.mark_down(name, why)


def checkout_files(checkout):
    began, names = lists.get(checkout, (0, None))
    if names is None or time.time() - began > LIST_SECONDS:
        names = [os.path.join(checkout, n) for n in farm.tracked(checkout)]
        lists[checkout] = (time.time(), names)
    return names


digests = {}


def digest(path):
    import hashlib
    try:
        st = os.stat(path)
        k = (st.st_mtime_ns, st.st_size)
        if digests.get(path, (None,))[0] != k:
            digests[path] = (k, hashlib.sha256(open(path, "rb").read()).hexdigest())
        return digests[path][1]
    except OSError:
        return None


# ---- From GitHub (farm 73; README, "Changing places: how a host is reached")
#
# A checkout new to a host (or after its copy was cleaned) is its whole tree: 12,000 files, about 330 MB.
# Over a slow link (the tailnet from elsewhere, a cloud host) that is minutes, for files GitHub already
# has. When the files a job still has to send would take longer than GIT_SECONDS over the host's link,
# the host fetches the commit the checkout is based on (its merge-base with its upstream: on GitHub)
# and writes the files that are as they are in it from there; what differs (the checkout's own edits,
# its unpushed commits, untracked files) goes over the link as before.
GIT_SECONDS = 15
GIT_MIN_BYTES = 32 << 20
GIT_MIN_FILES = 200
GIT_TIMEOUT = 900
bases = {}


def git(checkout, *args):
    out = subprocess.run(["git", "-C", checkout, *args], capture_output=True, timeout=60)
    return out.stdout.decode(errors="replace") if out.returncode == 0 else None


def github_url(checkout):
    """`origin`'s URL as anonymous HTTPS, when it is a GitHub repository (the hosts have no keys of
    their own), else None."""
    url = (git(checkout, "remote", "get-url", "origin") or "").strip()
    m = re.match(r"(?:git@github\.com:|ssh://git@github\.com/|https://github\.com/)([^/]+/[^/]+?)(?:\.git)?/?$", url)
    return f"https://github.com/{m.group(1)}" if m else None


def git_base(checkout):
    """(url, commit, {path: (mode, blob)}, {paths that differ here}) for `checkout`, kept LIST_SECONDS
    while its HEAD stays; None when it has no GitHub origin or no commit known to be there."""
    head = (git(checkout, "rev-parse", "HEAD") or "").strip()
    cached = bases.get(checkout)
    if cached and cached[0] == head and time.time() - cached[1] < LIST_SECONDS:
        return cached[2]
    url, base = github_url(checkout), None
    if url and head:
        for upstream in ("@{upstream}", "origin/HEAD", "origin/main"):
            base = (git(checkout, "merge-base", "HEAD", upstream) or "").strip() or None
            if base:
                break
    result = None
    if base:
        blobs = {}
        for entry in (git(checkout, "ls-tree", "-r", "-z", base) or "").split("\0"):
            meta, _, path = entry.partition("\t")
            words = meta.split()
            if path and len(words) == 3 and words[1] == "blob":
                blobs[path] = (words[0], words[2])
        changed = set((git(checkout, "diff", "--name-only", "-z", "--no-renames", base) or "").split("\0")) - {""}
        result = (url, base, blobs, changed)
    bases[checkout] = (head, time.time(), result)
    return result


def tree(root):
    return [os.path.join(d, f) for d, _, fs in os.walk(root) for f in fs]


def top(root, test):
    try:
        return [os.path.join(root, f) for f in os.listdir(root) if test(f)]
    except OSError:
        return []


def fingerprint(roots):
    """The tree `roots` (as a job's) hold here now: a hash of each file's path and stat. Two commands
    of one checkout whose fingerprints are the same run from one copy on a host (`farm.CopyUse`)."""
    h = hashlib.sha256()
    for root, kind in roots:
        files = checkout_files(root) if kind == "checkout" else tree(root)
        for p in sorted(files):
            st = stat(p)
            if st is not None:
                h.update(f"{p}\0{st[0]}\0{st[1]}\0{st[2]}\n".encode())
    return h.hexdigest()


def needed(job, since):
    """The files `job` may read, with their stats here: (path, (mtime_ns, size, mode))."""
    out = []
    for root, kind in job["roots"]:
        if kind == "checkout":
            make = lambda root=root: [(p, stat(p)) for p in checkout_files(root)]
        elif kind == "tree":
            make = lambda root=root: [(p, stat(p)) for p in tree(root)]
        elif kind == "deps":
            make = lambda root=root: [(p, stat(p)) for p in top(root, lambda f: f.endswith(".rmeta") or (f.startswith("lib") and f.endswith(".dylib")))]
        else:
            make = lambda root=root: [(p, stat(p)) for p in top(root, lambda f: True)]
        out += scans.files((root, kind), since, make)
    out += [(p, stat(p)) for p in job["files"]]
    return [(p, st) for p, st in out if st is not None]


def handle(conn):
    f = conn.makefile("rwb")
    try:
        job, _ = receive(f)
        if job is None:
            return
        last_job[0] = time.time()
        send(f, work(job))
    except Exception as e:
        try:
            import traceback
            where = traceback.format_exc().strip().splitlines()[-3:-1]
            send(f, {"code": -1, "stdout": "", "stderr": "", "read": {"?": None}, "why": f"the daemon failed: {e!r} ({' / '.join(w.strip() for w in where)})"})
        except OSError:
            pass
    finally:
        f.close()
        conn.close()


def failed(why):
    return {"code": -1, "stdout": "", "stderr": "", "read": {"?": None}, "why": why}


def what(job):
    """What a job runs, for the log: a compile's crate, else its command's first words."""
    argv = job.get("run", {}).get("argv") or []
    if "--crate-name" in argv:
        i = argv.index("--crate-name")
        if i + 1 < len(argv):
            return "compile " + argv[i + 1]
    return " ".join(os.path.basename(a) for a in argv[:3])[:80] or "?"


def work(job):
    """`run_job`, with its line in the daemon's log."""
    started = time.time()
    reply = run_job(job)
    t = reply.get("times") or {}
    stale = [p for p, seen in (reply.get("read") or {}).items() if seen is None and p != "?"]
    outputs = job.get("run", {}).get("outputs") or []
    staged = reply.get("staged") or {}
    missing = [os.path.basename(o) for o in outputs if o not in staged] if outputs and reply.get("code") == 0 else []
    log(f"{job.get('host')}: {what(job)}: code {reply.get('code')}"
        + (f" ({reply['why']})" if reply.get("why") else "")
        + f"; sent {t.get('files', 0)} files in {t.get('sync', '-')} s, ran {t.get('compile', '-')} s ({t.get('transport', '-')})"
        + f"; {len(staged)} outputs back" + (f", MISSING {missing}" if missing else "")
        + (f"; {len(stale)} reads unknown" if stale else "")
        + (f"; stderr {reply.get('stderr', '')[-200:]!r}" if reply.get("code") not in (0, None) and reply.get("stderr") else "")
        + f"; {round(time.time() - started, 2)} s in all")
    return reply


def run_job(job):
    """Sends what `job` may read, then runs it. What fails here never fails twice the same way: a
    host whose agent stopped or could not write is down for its back-off, and one whose run failed
    or read other files than this machine's is asked again what it holds (it may have been cleaned)."""
    if job.get("version") != farm.VERSION:
        # A newer caller: this daemon is the older install's, and makes way. An older one (a checkout
        # with an older farm) is refused: its caller then runs here.
        if (job.get("version") or 0) > farm.VERSION:
            stale_install[0] = True
        return failed(f"the mirror daemon is farm version {farm.VERSION}, the caller {job.get('version')}")
    name = job["host"]
    known = next((x for x in farm.hosts() if x["name"] == name), {"name": name})
    health = farm.health(known)
    if not health.get("ok"):
        return failed(f"{name} is not usable: {health.get('why')}")
    h = host(name)
    started = time.time()
    for d in job["run"].get("inplace", []):
        if not h.has_same(d):
            return failed(f"{name}'s own copy of {d} is missing or not this machine's")
    try:
        files = needed(job, job["since"])
        if job.get("verify"):
            for p, _ in files:
                h.sent.pop(p, None)
        # The `--extern` crates asked again: a compile against another version of one is wrong
        # under this one's key, where another file's difference only costs a resend.
        for p in job.get("files", []):
            h.sent.pop(p, None)
        h.learn([p for p, _ in files])
        todo = [(p, st) for p, st in files if h.sent.get(p) != list(st[:2])]
        size, mbps = sum(st[1] for _, st in todo), farm.link_mbps(health)
        # 0: the probe's 10 s were not enough to measure it (a relayed path): as slow as it gets.
        if size >= GIT_MIN_BYTES and mbps is not None and size / (max(mbps, 0.1) * (1 << 20)) > GIT_SECONDS:
            for root, kind in job["roots"]:
                if kind == "checkout":
                    h.from_git(root, [(p, st) for p, st in todo if p.startswith(root + "/")])
        for path, st in files:
            h.put(path, st)
        # A test command reads the checkout as it is here: what it deleted goes there too. A compile
        # skips this: it reads only what its dep-info names, and that is checked.
        if job.get("verify"):
            for root, kind in job["roots"]:
                if kind == "checkout":
                    h.prune(root, [p for p, _ in files if p.startswith(root + "/")])
    except OSError as e:
        drop(name, h, f"the mirror's connection broke: {e!r}")
        return failed(f"the connection to {name} broke while sending")
    sent = time.time()
    result = h.run(job["run"]) if h.alive() else None
    if result is None:
        drop(name, h, "its mirror agent stopped, or did not answer")
        reply = failed("the agent stopped")
    elif result["code"] == 70:
        drop(name, h, f"a file could not be written there (its disk full, or not writable): {result.get('stderr', '')[-200:]}")
        reply = result
    else:
        reply = result
        cwd = job["run"].get("cwd", "/")
        stale = [p for p, seen in result.get("read", {}).items()
                 if seen is None or list(stat(os.path.join(cwd, p)) or [])[:2] != seen]
        # 71: an output named the host's root (farm-agent): a fact of the crate, not of the copies.
        if (result["code"] != 0 and result["code"] != 71) or stale:
            h.sent.clear()
    reply["times"] = {"sync": round(sent - started, 3), "compile": round(time.time() - sent, 3), "files": len(files),
                      "transport": h.transport}
    return reply


# The installed farm's files, as they were when this daemon started: when `setup` installs another
# version, the daemon stops taking compiles (the next one starts the new daemon) and ends once its
# compiles end. A caller of another version is refused at once (`work`).
INSTALLED = [os.path.join(farm.SHARE, f) for f in ("farm.py", "mirror.py", "farm-agent")]
stale_install = [False]
busy = [0]
busy_lock = threading.Lock()


def installed():
    return [farm.stamp(p) for p in INSTALLED]


def counted(conn):
    with busy_lock:
        busy[0] += 1
    try:
        handle(conn)
    finally:
        with busy_lock:
            busy[0] -= 1


def serve():
    """The daemon: one per user; exits after IDLE_SECONDS without a compile, or once the installed
    farm is another version (`INSTALLED`)."""
    lock = farm.Lock(SOCKET + ".lock", blocking=False)
    if not lock.held:
        return
    started_as = installed()
    log(f"daemon started: farm version {farm.VERSION}")
    try:
        os.unlink(SOCKET)
    except OSError:
        pass
    server = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    server.bind(SOCKET)
    server.listen(256)
    server.settimeout(2)
    while time.time() - last_job[0] < IDLE_SECONDS and not stale_install[0] and installed() == started_as:
        try:
            conn, _ = server.accept()
        except socket.timeout:
            continue
        threading.Thread(target=counted, args=(conn,), daemon=True).start()
    server.close()
    os.unlink(SOCKET)
    log("daemon stops taking jobs: " + ("idle" if time.time() - last_job[0] >= IDLE_SECONDS else "another farm version is installed"))
    lock.release()
    # The compiles already taken finish (each is bounded by COMPILE_SECONDS); the next daemon may
    # already serve new ones.
    deadline = time.time() + farm.COMPILE_SECONDS
    while busy[0] and time.time() < deadline:
        time.sleep(0.2)
    for name, h in list(hosts.items()):
        h.stop()


def connect():
    for attempt in range(60):
        s = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        try:
            s.connect(SOCKET)
            return s
        except OSError:
            s.close()
        if attempt == 0:
            # The system's Python, whatever started this one: macOS's Local Network privacy keeps
            # another (Homebrew's) from connecting to the hosts ("No route to host").
            python = "/usr/bin/python3" if os.path.exists("/usr/bin/python3") else sys.executable
            # The daemon is every caller's, so it keeps no caller's own log (`RERAIL_FARM_LOG`):
            # test-mac-compiles' is in a directory it removes, and the daemon then failed every
            # send it logged (FileNotFoundError, 2026-11-20).
            env = {k: v for k, v in os.environ.items() if k != "RERAIL_FARM_LOG"}
            subprocess.Popen(["nice", "-n", "5", python, os.path.join(farm.SHARE, "mirror.py")], start_new_session=True,
                             stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, env=env)
        time.sleep(0.05)
    return None


def compile(job):
    """Asks the daemon to run `job` on its host; the daemon's reply, or None."""
    s = connect()
    if s is None:
        return None
    f = s.makefile("rwb")
    try:
        send(f, dict(job, version=farm.VERSION))
        reply, _ = receive(f)
        return reply
    finally:
        f.close()
        s.close()


if __name__ == "__main__":
    serve()
