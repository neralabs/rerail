"""The build farm: one compiler cache for every Rerail worktree, and the idle Macs for its misses.

See README.md beside this file. Two entry points use this module:

- `rustc-wrapper`, cargo's `RUSTC_WRAPPER` in Rerail's worktrees, sends each compile through the farm's
  sccache (its own server and cache, `PORT`).
- `farm-rustc`, the compiler that sccache runs on a miss, compiles here or on another Mac.
- `farm-cc` and `farm-c++`, build scripts' C compilers (`CC`, `CXX`), go through the same sccache.
"""
import concurrent.futures
import fcntl
import glob
import hashlib
import json
import os
import re
import shlex
import shutil
import socket
import subprocess
import sys
import threading
import time

# The farm's version: the mirror daemon, its callers and the agents on the hosts are one version
# (mirror.py). `setup` installs only a version at least as new as the installed one.
VERSION = 76
HOME = os.path.expanduser("~")
SHARE = os.path.join(HOME, ".local/share/rerail-farm")
CONFIG = os.path.join(HOME, ".config/rerail-farm")
STATE = os.path.join(HOME, "Library/Caches/rerail-farm")
SCCACHE = os.path.join(SHARE, "bin/sccache")

# Farm 20 removed benchmark leases. A checkout whose branch predates it has the old
# scripts/dev/quiet-run, which imports this module and would queue, drain and wait (or stop, finding
# no leases here): it is handed to the pass-through (scripts/dev/quiet-run, installed beside this),
# which runs its command at once. The pass-through never imports this module.
if sys.argv and os.path.basename(sys.argv[0]) == "quiet-run" and os.path.isfile(os.path.join(SHARE, "quiet-run")):
    os.environ["RERAIL_QUIET_RUN_CHECKOUT"] = os.path.realpath(os.path.join(os.path.dirname(os.path.realpath(sys.argv[0])), "../.."))
    os.execv(os.path.join(SHARE, "quiet-run"), [os.path.join(SHARE, "quiet-run")] + sys.argv[1:])
# test-remote and live-test-remote are installed beside this too (farm 34), and a checkout's copy
# is handed to them: every checkout's commands then take a host's copy of it by the same rules
# (`CopyUse`), whatever its branch has. Before, two commands of one checkout could each send its
# tree into one host's copy while the other ran there, and a run read the other's files.
for _script in ("test-remote", "live-test-remote"):
    _installed = os.path.join(SHARE, _script)
    if sys.argv and os.path.basename(sys.argv[0]) == _script and os.path.isfile(_installed) \
            and os.path.realpath(sys.argv[0]) != os.path.realpath(_installed):
        os.environ["RERAIL_FARM_CHECKOUT"] = os.path.realpath(os.path.join(os.path.dirname(os.path.realpath(sys.argv[0])), "../.."))
        os.execv(_installed, [_installed] + sys.argv[1:])
SCCACHE_CONF = os.path.join(CONFIG, "sccache.toml")
HOSTS = os.path.join(CONFIG, "hosts.json")
PORT = "4227"
# The cache's size; a machine with less disk to spare sets RERAIL_FARM_CACHE_GB (read when a new
# checkout joins and the configuration is written).
CACHE_SIZE_GB = int(os.environ.get("RERAIL_FARM_CACHE_GB") or 60)
# A workspace crate that missed this recently is being edited here: it compiles incrementally, uncached.
HOT_SECONDS = 2 * 3600
# A host nobody has touched for this long is idle: it takes a compile per core.
USER_IDLE_SECONDS = 300
# A remote step that takes longer than this has stalled: the compile runs here instead.
COPY_SECONDS = 120
COMPILE_SECONDS = 900
# What a crate's build reads as a path must be hashed as it is, not with its checkout stripped. Not
# RERAIL_FIXTURES_DIR: the tests read it as they run, and as they compile only to embed a fixture's
# text (`oracle!`, native/crates/lang/src/code_rule_dsl/fixtures.rs), which the key holds; hashed as it is, it made
# every test binary of every checkout its own (scripts/check/ci/path-free-builds.mjs keeps it so). A
# hit from another checkout names this checkout's fixtures in its dep-info: sccache writes the
# dep-info from its own `--emit=dep-info` run of this compile, never from the cache (upstream 81c2834,
# in build-sccache's BASE), so cargo watches the files this checkout embeds.
VERBATIM = "CARGO_MANIFEST_DIR,CARGO_MANIFEST_PATH,RERAIL_ORACLES_DIR"
# Where cargo keeps the crates it downloads: the same files at the same paths on every machine.
IN_PLACE = (os.path.join(HOME, ".cargo/registry/src"), os.path.join(HOME, ".cargo/git/checkouts"))
# Variables a remote compile must not see: this machine's jobserver, terminal and farm plumbing.
LOCAL_ONLY = ("MAKEFLAGS", "MFLAGS", "CARGO_MAKEFLAGS", "TMPDIR", "PWD", "OLDPWD", "SSH_AUTH_SOCK",
              "SSH_CONNECTION", "SSH_CLIENT", "SSH_TTY", "TERM_SESSION_ID", "__CF_USER_TEXT_ENCODING")


def log(message):
    if os.environ.get("RERAIL_FARM_LOG"):
        with open(os.environ["RERAIL_FARM_LOG"], "a") as f:
            f.write(f"{time.strftime('%H:%M:%S')} {os.getpid()} {message}\n")


# ---- rustc's arguments


def value(args, flag):
    """The value of `--flag v` or `--flag=v`, the last one given."""
    found = None
    for i, a in enumerate(args):
        if a == flag and i + 1 < len(args):
            found = args[i + 1]
        elif a.startswith(flag + "="):
            found = a[len(flag) + 1:]
    return found


def values(args, flag):
    out = []
    for i, a in enumerate(args):
        if a == flag and i + 1 < len(args):
            out.append(args[i + 1])
        elif a.startswith(flag + "="):
            out.append(a[len(flag) + 1:])
    return out


def codegen(args, key):
    """The value of `-C key=v` or `-Ckey=v`."""
    found = None
    for i, a in enumerate(args):
        opt = args[i + 1] if a == "-C" and i + 1 < len(args) else a[2:] if a.startswith("-C") and len(a) > 2 else None
        if opt is not None and opt.startswith(key + "="):
            found = opt[len(key) + 1:]
    return found


def without_incremental(args):
    """`args` without `-C incremental=…`, and that directory."""
    out, inc, skip = [], None, False
    for i, a in enumerate(args):
        if skip:
            skip = False
            continue
        if a == "-C" and i + 1 < len(args) and args[i + 1].startswith("incremental="):
            inc, skip = args[i + 1][len("incremental="):], True
            continue
        if a.startswith("-Cincremental="):
            inc = a[len("-Cincremental="):]
            continue
        out.append(a)
    return out, inc


def emits(args):
    kinds = set()
    for e in values(args, "--emit"):
        kinds.update(k.split("=")[0] for k in e.split(","))
    return kinds or {"link"}


def linux_compiles(args):
    """Whether a Linux host can compile this Mac's crate to the same bytes (`mac_compiles`, README
    "Mac compiles on a Linux host"): its rustc cross-compiles for aarch64-apple-darwin, reading
    every file at this Mac's path. A proc-macro it loads is a macOS library: the host builds it as
    a Linux one from how it was compiled here (`host_builds`), so one built before that was
    recorded keeps the compile here."""
    externs = [e.split("=", 1)[1] for e in values(args, "--extern") if "=" in e]
    return all(e.endswith((".rlib", ".rmeta")) or (e.endswith(".dylib") and host_builds(os.path.abspath(e))[1] is None)
               for e in externs)


def toolchain_of(rustc):
    """The rustup toolchain `rustc` is of (`1.99.1`), from its path; None for another rustc."""
    m = re.search(r"/toolchains/([^/]+)-aarch64-apple-darwin/bin/rustc$", rustc)
    return m.group(1) if m else None


def call_stem(out_dir, crate, extra):
    """What names a compile's outputs, whatever their kinds: `<out-dir>/<crate><extra>`."""
    return os.path.join(os.path.abspath(out_dir), crate + extra)


def stem_of(path):
    """`call_stem` of an output file (`.../libfoo-abc.rlib`, `.rmeta`, `.dylib`)."""
    d, f = os.path.split(path)
    return os.path.join(d, os.path.splitext(f[3:] if f.startswith("lib") else f)[0])


def record_call(args, out_dir, crate, env):
    """Keeps how a registry library or proc-macro was compiled here (cargo's arguments, before the
    farm's own), under `calls/` by its outputs' stem: a Linux host builds a proc-macro a compile
    loads from it (`host_builds`), and sccache's hits never reach farm-rustc, so the wrapper keeps
    it. Rewritten only when it changed; a record unused for a week goes (a 1 in 200 sweep)."""
    if not out_dir or "--test" in args or not any(os.getcwd().startswith(p + "/") for p in IN_PLACE):
        return
    types = set()
    for t in values(args, "--crate-type"):
        types.update(t.split(","))
    if not types or not types <= {"lib", "rlib", "proc-macro"}:
        return
    path = state("calls", key(call_stem(out_dir, crate, codegen(args, "extra-filename") or "")))
    rec = {"cwd": os.getcwd(), "args": args, "proc_macro": "proc-macro" in types,
           "env": {k: v for k, v in env.items() if k.startswith("CARGO") or k in ("OUT_DIR", "RUSTFLAGS")}}
    text = json.dumps(rec, sort_keys=True)
    try:
        same = open(path).read() == text
    except OSError:
        same = False
    if same:
        os.utime(path)
    else:
        with open(path + ".tmp", "w") as f:
            f.write(text)
        os.replace(path + ".tmp", path)
    if os.urandom(1)[0] < 2:
        cutoff = time.time() - 7 * 86400
        d = os.path.dirname(path)
        for n in os.listdir(d):
            try:
                if os.stat(os.path.join(d, n)).st_mtime < cutoff:
                    os.unlink(os.path.join(d, n))
            except OSError:
                pass


def host_builds(dylib):
    """The recorded compiles (`record_call`) that make the proc-macro `dylib` and what it links,
    dependencies first: a Linux host builds them as Linux libraries (farm-agent, `pm_build`).
    (calls, None), or (None, why not)."""
    order, seen = [], set()

    def visit(path):
        stem = stem_of(path)
        if stem in seen:
            return None
        seen.add(stem)
        rec = read_json(state("calls", key(stem)), None)
        if rec is None:
            return f"no record of how {os.path.basename(path)} was compiled (a build before farm 32)"
        for e in values(rec["args"], "--extern"):
            if "=" in e:
                why = visit(os.path.abspath(e.split("=", 1)[1]))
                if why:
                    return why
        order.append(rec)
        return None
    why = visit(dylib)
    return (None, why) if why else (order, None)


def remote_eligible(args):
    """A library's compile: its outputs are files in `--out-dir`, and it links nothing."""
    types = set()
    for t in values(args, "--crate-type"):
        types.update(t.split(","))
    # A compile for another target (cargo-linux's) stays here: the Macs' toolchains have no std of it.
    target = value(args, "--target")
    return types <= {"lib", "rlib"} and "--test" not in args and value(args, "--out-dir") is not None \
        and target in (None, "aarch64-apple-darwin")


# ---- places


def checkout_of(path):
    """The checkout (worktree) holding `path`: the nearest directory above it with a `.git`, or that is
    Rerail's root (a copy synced without its `.git`, as on the build boxes)."""
    path = os.path.abspath(path)
    while path != "/":
        if os.path.exists(os.path.join(path, ".git")) or is_rerail(path):
            return path
        path = os.path.dirname(path)
    return None


def stamp(path):
    try:
        st = os.stat(path)
        return st.st_mtime_ns, st.st_size
    except OSError:
        return None


def is_rerail(checkout):
    """Whether `checkout` is one of Rerail's: other projects keep plain sccache and their own C compiler."""
    try:
        return checkout is not None and 'members = ["native"' in open(os.path.join(checkout, "Cargo.toml")).read()
    except OSError:
        return False


def key(text):
    return hashlib.sha1(text.encode()).hexdigest()[:16]


def state(*parts):
    path = os.path.join(STATE, *parts)
    os.makedirs(os.path.dirname(path), exist_ok=True)
    return path


class Lock:
    def __init__(self, path, blocking=True):
        self.f = open(path, "a+")
        self.held = True
        try:
            fcntl.flock(self.f, fcntl.LOCK_EX | (0 if blocking else fcntl.LOCK_NB))
        except BlockingIOError:
            self.held = False
        self.path = path

    def used(self):
        """Stamps the lock's time: a slot taken for a job (not one taken to count the free ones). A
        guest's watcher (guest.py) reads its slots' times to see a job that ran between its looks."""
        try:
            os.utime(self.path)
        except OSError:
            pass

    def release(self):
        if self.held:
            fcntl.flock(self.f, fcntl.LOCK_UN)
            self.held = False
        self.f.close()


class CopyUse:
    """A command's use of `checkout`'s copy on `host` (its files under the host's farm root, at the
    checkout's path, where its warm target directory's paths point): one tree at a time. Locks here,
    on this machine, which sends every one of its trees:
      - `.send`, while a tree is sent: held a few seconds;
      - `.tree`, held shared by every command running from the copy, alone by a Relax session (it
        sends each save); its content names the tree last sent whole (`fingerprint`).
    A command finds the copy idle (`sends`: it sends its tree, then runs), or running from the very
    tree it has (it runs too, sending nothing), or else not for it now (`held` false: another host,
    or a wait). `alone` (a Relax session) takes it only idle. Two commands of one checkout once
    sent their trees into one copy while the other ran there: a run read the other's files, and
    failed as if a merge had broken it (2026-11-18)."""

    def __init__(self, host, checkout, fingerprint, alone=False):
        base = state("tests", f"{host}.{key(checkout)}")
        self.alone, self.fingerprint, self.held, self.sends, self.f = alone, fingerprint, False, False, None
        self.send = Lock(base + ".send", blocking=False)
        if not self.send.held:
            self.send.release()
            return
        f = open(base + ".tree", "a+")
        try:
            fcntl.flock(f, fcntl.LOCK_EX | fcntl.LOCK_NB)
            self.sends = True
            # (named again once the whole tree is there: a send cut short leaves a copy of no tree)
            f.seek(0)
            f.truncate()
            f.flush()
        except BlockingIOError:
            f.seek(0)
            if alone or f.read() != fingerprint:
                f.close()
                self.send.release()
                return
            try:
                fcntl.flock(f, fcntl.LOCK_SH | fcntl.LOCK_NB)
            except BlockingIOError:
                # (a Relax session's, or a sender's that took it between the read and here)
                f.close()
                self.send.release()
                return
            f.seek(0)
            if f.read() != fingerprint:
                f.close()
                self.send.release()
                return
            self.send.release()
        self.f, self.held = f, True

    def sent(self):
        """The tree is there whole (`sends`): named, and shared with the commands of the same tree
        from now on; a session keeps the copy alone."""
        if not self.sends:
            return
        self.f.seek(0)
        self.f.truncate()
        if not self.alone:
            self.f.write(self.fingerprint)
            self.f.flush()
            # (under `.send`: no other command looks between the two)
            fcntl.flock(self.f, fcntl.LOCK_SH)
        self.send.release()

    def release(self):
        if self.f:
            self.f.close()
            self.f = None
        self.send.release()
        self.held = False


# ---- the farm's sccache


def sccache_env(env):
    # Either one in the environment replaces the configuration's whole disk cache (its directory
    # becomes sccache's default, another server's): the farm's cache is the configuration's.
    env.pop("SCCACHE_DIR", None)
    env.pop("SCCACHE_CACHE_SIZE", None)
    env.update(
        SCCACHE_SERVER_PORT=PORT,
        SCCACHE_CONF=SCCACHE_CONF,
        SCCACHE_BASEDIRS_REMAP_PATHS="1",
        SCCACHE_BASEDIRS_VERBATIM_ENV_DEPS=VERBATIM,
        # Proc macros, build scripts and the engine's cdylib are cached too (`same_in_every_checkout`).
        SCCACHE_CACHE_LINKED="1",
        # The server restarts when a new worktree joins (`join`): a compile it drops runs here instead.
        SCCACHE_IGNORE_SERVER_IO_ERROR="1",
    )
    return env


def basedirs():
    try:
        return set(json.load(open(SCCACHE_CONF + ".basedirs")))
    except (OSError, ValueError):
        return set()


def join(checkout):
    """Makes `checkout` one of the server's basedirs: every worktree of its repository is, so the server
    restarts once per new worktree, not once per checkout."""
    if checkout in basedirs():
        return
    lock = Lock(state("sccache.lock"))
    try:
        if checkout in basedirs():
            return
        listed = subprocess.run(["git", "-C", checkout, "worktree", "list", "--porcelain"], capture_output=True, text=True).stdout
        dirs = basedirs() | {checkout} | {line[len("worktree "):] for line in listed.splitlines() if line.startswith("worktree ")}
        write_conf(sorted(dirs))
        env = sccache_env(dict(os.environ))
        subprocess.run([SCCACHE, "--stop-server"], env=env, capture_output=True)
        log(f"sccache: {len(dirs)} basedirs, restarted for {checkout}")
    finally:
        lock.release()


def write_conf(dirs):
    os.makedirs(CONFIG, exist_ok=True)
    cache = os.path.join(STATE, "sccache")
    lines = ["# Written by scripts/build/farm (farm.py): the farm's sccache, for Rerail's worktrees only.",
             "basedirs = [" + ", ".join(json.dumps(d) for d in dirs) + "]", "", "[cache.disk]",
             f"dir = {json.dumps(cache)}", f"size = {CACHE_SIZE_GB * 1024 ** 3}", ""]
    tmp = SCCACHE_CONF + ".tmp"
    open(tmp, "w").write("\n".join(lines))
    os.replace(tmp, SCCACHE_CONF)
    json.dump(dirs, open(SCCACHE_CONF + ".basedirs.tmp", "w"))
    os.replace(SCCACHE_CONF + ".basedirs.tmp", SCCACHE_CONF + ".basedirs")


def shim(rustc):
    """The compiler sccache is given for `rustc`: a directory of its own per rustc and its mtime, since
    sccache keeps what it learnt of a compiler (version, sysroot) by the compiler's path."""
    real = os.path.realpath(rustc)
    stamp = f"{real}:{os.stat(real).st_mtime_ns}"
    d = os.path.join(SHARE, "shims", key(stamp))
    path = os.path.join(d, "rustc")
    if not os.path.exists(path):
        os.makedirs(d, exist_ok=True)
        open(os.path.join(d, "real.tmp"), "w").write(rustc)
        os.replace(os.path.join(d, "real.tmp"), os.path.join(d, "real"))
        try:
            os.symlink(os.path.join(SHARE, "farm-rustc"), path)
        except FileExistsError:
            pass
    return path


def hot_marker(out_dir, crate, extra):
    return state("hot", key(out_dir), crate + (extra or ""))


LINKED = {"proc-macro", "cdylib", "dylib", "bin"}


def linked_types(args):
    """The crate types of a compile, a test harness (`--test`) as `bin`: an executable rustc links."""
    types = set()
    for t in values(args, "--crate-type"):
        types.update(t.split(","))
    if "--test" in args:
        types.add("bin")
    return types


def fresh_inode(path):
    """Replaces the program at `path` with a copy of itself, in a file of its own. The farm's sccache
    writes a hit's files while its other threads start compilers, each of which holds the file open
    until it execs: cargo running the program then fails with "Text file busy" (ETXTBSY; twice in an
    hour on the build boxes, 2026-11-18). The copy is a file only this process wrote and closed. A
    copy that fails (a full disk, a refused write) keeps the program as the compile wrote it: the
    compile succeeded, and only this bookkeeping did not."""
    tmp = f"{path}.farm-{os.getpid()}"
    try:
        shutil.copy2(path, tmp)
        os.replace(tmp, path)
    except FileNotFoundError:
        pass  # no program: the compile failed, or wrote none
    except OSError as e:
        # The partial copy goes first: it frees the space a full disk needs for the log line.
        try:
            os.unlink(tmp)
        except OSError:
            pass
        log(f"fresh_inode: {path} kept as written: {e}")


def same_in_every_checkout(args, out_dir, crate, checkout=None):
    """Arguments that keep what rustc links (a proc macro's dylib, a build script, the engine's cdylib)
    free of its checkout's and target directory's paths: its install name and the debug map's paths
    to the objects it links. The farm's sccache caches these (`SCCACHE_CACHE_LINKED`), and every crate
    that uses a proc macro hashes its dylib. A cached one's debug map names objects of the target
    directory that compiled it: elsewhere, its own code has no line tables."""
    types = linked_types(args)
    if not types & LINKED or not out_dir:
        return []
    # `<target>/<profile>/deps`: the debug map's paths start at the profile's directory.
    target = os.path.dirname(os.path.dirname(os.path.abspath(out_dir)))
    # Paths in its metadata and its crate hash, such as a build script's OUT_DIR that it includes.
    # rustc applies the last prefix that matches: the target directory may be inside the checkout.
    checkout = checkout or checkout_of(os.getcwd())
    out = ["--remap-path-prefix", f"{checkout}=/rerail-farm/checkout"] if checkout else []
    out += ["--remap-path-prefix", f"{target}=/rerail-farm/target"]
    # ld64's own flags: a macOS link only (cargo-linux's links are lld's, for Linux).
    if sys.platform == "darwin" and value(args, "--target") in (None, "aarch64-apple-darwin"):
        # The path as a link-arg of its own (`link-arg=<path>`), where sccache strips a basedir from
        # its key: in `-Wl,-oso_prefix,<path>` it would not, and each checkout would key apart.
        out += ["-C", "link-arg=-Xlinker", "-C", "link-arg=-oso_prefix", "-C", "link-arg=-Xlinker", "-C", f"link-arg={target}/"]
        # A cdylib's file name has no hash suffix; a proc macro's and a dylib's has.
        name = f"lib{crate}.dylib" if "cdylib" in types else \
            f"lib{crate}{codegen(args, 'extra-filename') or ''}.dylib" if types & {"proc-macro", "dylib"} else None
        if name:
            out += ["-C", f"link-arg=-Wl,-install_name,@rpath/{name}"]
    return out


def sccache_remaps(cwd, out_dir, dirs):
    """The `--remap-path-prefix` arguments the farm's sccache puts before a compile's own when it runs
    it (SCCACHE_BASEDIRS_REMAP_PATHS; `basedirs_remap_arguments` in sccache-patches/0000), in its
    order. A hot compile runs rustc without sccache and passes them itself: rustc counts the remaps
    in its incremental state's options, so a crate compiled once each way threw that state away
    and compiled whole (the first edit after a miss: 528 s CPU for 10 crates, against 41 s)."""
    out = os.path.join(cwd, out_dir or ".")
    if ".." in cwd.split(os.sep) or ".." in out.split(os.sep):
        return []
    def ancestors(p):
        while True:
            yield p
            parent = os.path.dirname(p)
            if parent == p:
                return
            p = parent
    def depth(p):
        return len([c for c in p.split(os.sep) if c])
    def up_to(d):
        return os.path.join(*[".."] * (depth(cwd) - depth(d))) if depth(cwd) > depth(d) else ""
    args = []
    in_cwd = [d for d in ancestors(cwd) if d in dirs]
    for d in reversed(in_cwd):
        if d != cwd:
            args += ["--remap-path-prefix", f"{d}={up_to(d)}"]
    if in_cwd:
        args += ["--remap-path-prefix", f"{cwd}=."]
    in_out = [d for d in ancestors(out) if d in dirs and not (cwd == d or cwd.startswith(d + os.sep))]
    if in_out:
        root = in_out[-1]
        for d in reversed(in_out):
            to = None
            for outer in in_cwd:
                if d == outer or d.startswith(outer + os.sep):
                    to = os.path.join(up_to(outer), os.path.relpath(d, outer)) if d != outer else up_to(outer)
                    break
            if to is None:
                rest = os.path.relpath(d, root)
                to = "/sccache/basedir" + ("" if rest == "." else "/" + rest)
            args += ["--remap-path-prefix", f"{d}={to}"]
    return args


TIDY_SECONDS = 15 * 60
# `diagnose --brief` after a clean runs at most this often per checkout: its findings change slowly.
DIAGNOSE_SECONDS = 3600


def target_of(out_dir):
    """The cargo target directory `out_dir` is in, or None."""
    d = os.path.realpath(out_dir or "")
    for _ in range(4):
        if os.path.isfile(os.path.join(d, "CACHEDIR.TAG")):
            return d
        d = os.path.dirname(d)
    return None


def record(target):
    """Notes that a build ran in `target` now: the targets `free-local` may free, and when each was
    last built. Written once, then touched (at most a minute apart)."""
    path = state("targets", key(target))
    try:
        if time.time() - os.path.getmtime(path) < 60:
            return
        os.utime(path)
    except OSError:
        try:
            with open(path, "w") as f:
                f.write(target)
        except OSError:
            pass


# How often a build looks at this Mac's free disk (statvfs: a few microseconds).
DISK_SECONDS = 120


def guard_disk():
    """Starts `free-local` (detached, at nice 19) when this Mac's free disk is under its floor
    (`local_min_free_gb`). Looked at by one build at most every DISK_SECONDS. statvfs is the first
    look; free-local then asks what macOS would give an important write, which also counts what it
    purges."""
    claim = state("disk", str(int(time.time() // DISK_SECONDS)))
    try:
        os.close(os.open(claim, os.O_CREAT | os.O_EXCL | os.O_WRONLY))
    except OSError:
        return
    for old in os.listdir(os.path.dirname(claim)):
        if old != os.path.basename(claim):
            try:
                os.unlink(os.path.join(os.path.dirname(claim), old))
            except OSError:
                pass
    st = os.statvfs(HOME)
    if st.f_bavail * st.f_frsize / 1e9 >= config().get("local_min_free_gb", 200):
        return
    script = os.path.join(SHARE, "free-local")
    if os.path.exists(script):
        with open(state("free-local.out"), "a") as out:
            subprocess.Popen(["nice", "-n", "19", sys.executable, script], stdin=subprocess.DEVNULL, stdout=out, stderr=out,
                             start_new_session=True, close_fds=True)


def tidy(target, checkout):
    """Starts `clean-target --wait` on `target`, at most once every 15 minutes per target directory:
    Rerail's worktrees together write terabytes of builds a day, and what the next build cannot use
    goes after the build ends (it waits for cargo's lock). Then, at most hourly, `diagnose --brief` on
    the checkout, whose findings `advise` prints at the next builds. Detached, at nice 19."""
    if os.environ.get("RERAIL_FARM_NO_TIDY"):
        return
    record(target)
    guard_disk()
    script = os.path.join(SHARE, "clean-target")
    if target is None or not os.path.exists(script):
        return
    stamp = state("tidy", key(target))
    try:
        if time.time() - os.stat(stamp).st_mtime < TIDY_SECONDS:
            return
    except OSError:
        pass
    # One starter per period: whoever creates the claim starts it.
    claim = stamp + f".{int(time.time() // TIDY_SECONDS)}"
    try:
        os.close(os.open(claim, os.O_CREAT | os.O_EXCL | os.O_WRONLY))
    except OSError:
        return
    open(stamp, "w").close()
    for old in os.listdir(os.path.dirname(stamp)):
        # The claims only (`<key>.<hour>`), not the log or the findings beside them.
        if re.fullmatch(re.escape(os.path.basename(stamp)) + r"\.\d+", old) and old != os.path.basename(claim):
            try:
                os.unlink(os.path.join(os.path.dirname(stamp), old))
            except OSError:
                pass
    findings = findings_path(checkout)
    with open(stamp + ".log", "a") as out:
        subprocess.Popen(["nice", "-n", "19", "/bin/sh", "-c",
                          '"$0" --wait "$1"; [ -n "$(find "$4" -mmin -"$5" 2>/dev/null)" ] || '
                          '{ "$2" --brief "$3" > "$4.tmp" 2>/dev/null && mv "$4.tmp" "$4"; }',
                          script, target, os.path.join(SHARE, "diagnose"), checkout, findings,
                          str(DIAGNOSE_SECONDS // 60)],
                         stdin=subprocess.DEVNULL, stdout=out, stderr=out, start_new_session=True, close_fds=True)


def findings_path(checkout):
    return state("findings", key(checkout))


ADVICE_SECONDS = 3 * 3600


# Options of `cargo test` and `cargo nextest run` that take a value (so the value is no test filter).
VALUED = {"-p", "--package", "--profile", "--features", "-F", "-j", "--jobs", "--target", "--target-dir",
          "--manifest-path", "--bin", "--test", "--example", "--bench", "--color", "--config", "-Z",
          "--message-format", "--partition", "--test-threads", "--retries", "--archive-file", "--cargo-profile"}


# A workspace crate compiled in a second variant (another feature set) within this long of the first
# is told: both stay current, each compiled per edit, each with 1-3 GB of incremental state (the
# cleaner keeps unused incremental state as long: scripts/dev/clean-target).
VARIANT_SECONDS = 2 * 3600
# ... and the checkout's builds repeat it this long.
VARIANT_ADVICE_SECONDS = 3 * 3600
# The engine's own variants are the tests' (cfg(test), without its `test-hooks`) and the CLI's: they
# are inherent, and no crate is built above it.
VARIANT_EXEMPT = {"rerail_engine"}


def features_of(args):
    return sorted(v[len('feature="'):-1] for v in values(args, "--cfg") if v.startswith('feature="') and v.endswith('"'))


def variant_hint(plus, minus):
    """What to do about a variant whose features differ by `plus` and `minus` from the earlier one."""
    changed = set(plus) | set(minus)
    if "test-hooks" in changed:
        return ("build the CLI with the tests' features: `nice -n 19 cargo build --bin rerail-engine --features "
                "test-hooks` (AGENTS.md)")
    if "default" in changed:
        return ("a crate's `default` differs from what the engine gives it: scripts/check/check_dev_features.py names "
                "the manifest to fix")
    return (f"a build with other features ({', '.join(sorted(changed))}) compiles every crate below again: run it on "
            "a farm host (scripts/dev/test-remote), not in this worktree's target directory")


def note_variant(checkout, args, out_dir, crate):
    """Records the variant (feature set) this compile of a workspace crate builds, and when a recent
    compile of the same crate in the same target and profile built another, says so on stderr and in
    the checkout's next builds (`variant_advice`). Cascades (the same features over another
    dependency graph, as after a Cargo.toml change) are not told: the crate whose features differ is."""
    if crate in VARIANT_EXEMPT or not out_dir:
        return
    src = next((a for a in args if a.endswith(".rs") and not a.startswith("-")), None)
    if src is None or (os.path.isabs(src) and not src.startswith(checkout + os.sep)):
        return  # a registry or git dependency: its features follow the workspace's
    meta = codegen(args, "metadata")
    if not meta:
        return
    # Every package's build script is crate `build_script_build`: the package tells them apart.
    package = os.environ.get("CARGO_PKG_NAME")
    if package and package.replace("-", "_") != crate:
        crate = f"{package} ({crate})"
    kind = "test" if "--test" in args else ",".join(sorted(set(",".join(values(args, "--crate-type")).split(",")))) or "lib"
    features = features_of(args)
    now = time.time()
    path = state("variants", key(os.path.dirname(os.path.realpath(out_dir))), key(crate) + ".json")
    seen = [e for e in read_json(path, []) if now - e.get("at", 0) < VARIANT_SECONDS]
    same = [e for e in seen if e["meta"] == meta]
    if same:
        for e in same:
            e["at"] = now
        write_json(path, seen)
        return
    try:
        cmd = subprocess.run(["ps", "-o", "args=", "-p", str(os.getppid())], capture_output=True, text=True,
                             timeout=5).stdout.strip()
    except (OSError, subprocess.TimeoutExpired):
        cmd = ""
    alike = [e for e in seen if e["kind"] == kind]
    other = [e for e in alike if e["features"] != features]
    seen.append({"meta": meta, "kind": kind, "features": features, "at": now, "cmd": cmd[:300]})
    write_json(path, seen)
    # A feature set seen before is a cascade (another dependency graph) or a known variant, told already.
    if not other or any(e["features"] == features for e in alike):
        return
    # The nearest earlier feature set: the difference is then what this build changed.
    prev = min(other, key=lambda e: (len(set(e["features"]) ^ set(features)), -e["at"]))
    plus = [f for f in features if f not in prev["features"]]
    minus = [f for f in prev["features"] if f not in features]
    diff = ", ".join([f"+{f}" for f in plus] + [f"-{f}" for f in minus])
    # One message per cargo command and difference, however many crates it varies: the record keeps
    # them all, and the checkout's next builds say it with the crates named.
    advice = state("variants", key(checkout) + ".advice.json")
    entries = [e for e in read_json(advice, []) if now - e.get("at", 0) < VARIANT_ADVICE_SECONDS]
    mine = next((e for e in entries if e["diff"] == diff and e.get("cargo") == os.getppid()), None)
    if mine:
        mine["crates"] = sorted(set(mine["crates"]) | {crate})
        mine["at"] = now
    else:
        entries = [e for e in entries if e["diff"] != diff]
        mine = {"at": now, "diff": diff, "crates": [crate], "cargo": os.getppid(), "prev_at": prev["at"],
                "prev_cmd": short_cargo(prev.get("cmd", "")), "hint": variant_hint(plus, minus)}
        entries.append(mine)
        sys.stderr.write(f"warning: rerail-farm: {variant_text(mine)}\n")
        sys.stderr.flush()
    write_json(advice, entries)


def variant_text(e):
    crates = ", ".join(e["crates"][:6]) + (f" and {len(e['crates']) - 6} more" if len(e["crates"]) > 6 else "")
    hint = e["hint"][:1].upper() + e["hint"][1:]
    return (f"this checkout's builds compile {crates} a second way, with features {e['diff']} against the build of "
            f"{time.strftime('%H:%M', time.localtime(e['prev_at']))} (`{e['prev_cmd']}`). Each variant is compiled at "
            f"every edit, with every crate above it, and keeps 1-3 GB of incremental state. {hint}")


def short_cargo(cmd):
    """`cmd` from its `cargo` word on, for a message."""
    words = cmd.split()
    for i, w in enumerate(words):
        if os.path.basename(w) == "cargo":
            return " ".join(words[i:])[:160]
    return cmd[:160]


def variant_advice(checkout):
    """The variant warnings `advise` repeats at `checkout`'s builds, the latest few."""
    now = time.time()
    entries = [e for e in read_json(state("variants", key(checkout) + ".advice.json"), [])
               if now - e.get("at", 0) < VARIANT_ADVICE_SECONDS]
    return [variant_text(e) for e in sorted(entries, key=lambda e: -e["at"])[:3]]


def cli_without_hooks(pid, checkout):
    """True when cargo process `pid` builds the engine's CLI for development without `test-hooks`:
    `cargo build` or `cargo run` of `rerail-engine` (by `--bin` or `-p`, or with no package named, from
    `native/`) on the dev or debugging profile, for this machine. Such a build compiles every
    dependency crate apart from the tests' build, and keeps a second set of incremental state
    (native/Cargo.toml, `test-hooks`)."""
    try:
        words = subprocess.run(["ps", "-o", "args=", "-p", str(pid)], capture_output=True, text=True,
                               timeout=5).stdout.split()
    except (OSError, subprocess.TimeoutExpired):
        return False
    for i, w in enumerate(words):
        if w in ("build", "run", "b", "r"):
            rest = words[i + 1:]
            break
    else:
        return False
    if "--" in rest:
        rest = rest[:rest.index("--")]
    if any("test-hooks" in r or r == "--all-features" or r == "--no-default-features" for r in rest):
        return False
    if any(r in ("--release", "-r") or r.startswith("--target") for r in rest):
        return False
    for j, r in enumerate(rest):
        prof = r.split("=", 1)[1] if r.startswith("--profile=") else (rest[j + 1] if r == "--profile" and j + 1 < len(rest) else None)
        if prof is not None and prof not in ("dev", "debugging"):
            return False
    named = [r.split("=", 1)[1] if "=" in r else (rest[j + 1] if j + 1 < len(rest) else "")
             for j, r in enumerate(rest) if r.split("=", 1)[0] in ("--bin", "-p", "--package")]
    if named:
        return "rerail-engine" in named
    if any(r in ("--lib", "--bins", "--examples", "--workspace", "--all-targets") for r in rest):
        return False
    try:
        out = subprocess.run(["lsof", "-a", "-p", str(pid), "-d", "cwd", "-Fn"], capture_output=True, text=True,
                             timeout=5).stdout
    except (OSError, subprocess.TimeoutExpired):
        return False
    cwd = next((l[1:] for l in out.splitlines() if l.startswith("n")), "")
    return bool(checkout) and os.path.realpath(cwd) == os.path.realpath(os.path.join(checkout, "native"))


def whole_tier(pid, filtered=False):
    """The command line of cargo process `pid` when it runs a whole test tier here (`cargo test` or
    `cargo nextest run` with no filter, or nextest's gate profile), else None; with `filtered`, any
    test run's."""
    def ps(pid):
        try:
            out = subprocess.run(["ps", "-o", "ppid=,args=", "-p", str(pid)], capture_output=True, text=True,
                                 timeout=5).stdout.split()
        except (OSError, subprocess.TimeoutExpired):
            return None, []
        return (out[0], out[1:]) if out else (None, [])
    parent, words = ps(pid)
    # nextest builds through `cargo test --no-run`: its own command line, above, has the filter
    if "--no-run" in words and parent:
        _, words = ps(parent)
        if "nextest" not in words:
            return None
    for i, w in enumerate(words):
        if w == "test" or (w == "run" and "nextest" in words[:i]):
            rest = words[i + 1:]
            break
    else:
        return None
    if "nextest" in words and any(r == "gate" or r == "--profile=gate" for r in rest):
        return " ".join(words)
    j = 0
    while j < len(rest):
        r = rest[j]
        if r == "--" or r in ("-E", "--filterset", "--filter-expr") or r.startswith(("-E=", "--filterset=")):
            return " ".join(words) if filtered else None  # a filter (after `--`, or an expression)
        if r in VALUED:
            j += 2
            continue
        if not r.startswith("-"):
            return " ".join(words) if filtered else None  # a test name filter
        j += 1
    return " ".join(words)


def advise(checkout, rustc):
    """At the first compile of each cargo command (once per cargo process): what this build does
    that it should not, on stderr, where the agent running it reads it. Its own nice value, a rustc
    other than the checkout pins, and the checkout's latest `diagnose --brief` findings (the cleaning
    job writes them, at most hourly). RERAIL_FARM_QUIET=1 keeps it quiet."""
    if os.environ.get("RERAIL_FARM_QUIET"):
        return
    cargo = os.getppid()
    said = state("said", str(cargo))
    try:
        if time.time() - os.stat(said).st_mtime < ADVICE_SECONDS:
            return
    except OSError:
        pass
    try:
        open(said, "w").close()
        for name in os.listdir(os.path.dirname(said)):
            if name.isdigit():
                try:
                    os.kill(int(name), 0)
                except ProcessLookupError:
                    os.unlink(os.path.join(os.path.dirname(said), name))
                except OSError:
                    pass
    except OSError:
        return
    lines = []
    nice = os.getpriority(os.PRIO_PROCESS, 0)
    if nice < 19:
        lines.append(f"this build runs at nice {nice}: run every build and test at `nice -n 19` (AGENTS.md)")
    m = re.search(r"/toolchains/(\d+\.\d+\.\d+)-", rustc)
    try:
        pinned = re.search(r'^\s*channel\s*=\s*"(\d+\.\d+\.\d+)"', open(os.path.join(checkout, "rust-toolchain.toml")).read(), re.M)
    except OSError:
        pinned = None
    if m and pinned and m.group(1) != pinned.group(1):
        lines.append(f"this build runs rustc {m.group(1)}, but the checkout pins {pinned.group(1)}: its crates are cached "
                     "apart from every other worktree's. Use rustup's cargo (`which cargo` is ~/.cargo/bin/cargo), "
                     "without `cargo +VERSION` or RUSTUP_TOOLCHAIN")
    tier = whole_tier(cargo, filtered=True)
    if tier and not os.environ.get("RERAIL_FARM_TESTS_HERE"):
        free = [h for h in usable("tests") if free_test_slots(h)]
        if free:
            lines.append(f"this command builds and runs tests here while {free[0]['name']} has a free test slot: "
                         f"`scripts/dev/test-remote -- {tier.split(' ', 1)[-1]}` runs it there, in a warm target "
                         "directory of this checkout's, and leaves this machine to the edit loop "
                         "(RERAIL_FARM_TESTS_HERE=1 says it must run here)")
    if cli_without_hooks(cargo, checkout):
        lines.append("this builds the engine's CLI without `--features test-hooks`, so every dependency crate is compiled "
                     "apart from the tests' build of it, and keeps a second set of incremental state: "
                     "`nice -n 19 cargo build --bin rerail-engine --features test-hooks` (AGENTS.md)")
    lines += variant_advice(checkout)
    try:
        f = findings_path(checkout)
        if time.time() - os.stat(f).st_mtime < 2 * DIAGNOSE_SECONDS:
            lines += [l.rstrip() for l in open(f) if l.strip()]
    except OSError:
        pass
    if lines:
        out = ["warning: rerail-farm: this checkout's builds miss the shared cache or the machine's rules:"]
        out += [f"warning: rerail-farm:   {l}" for l in lines[:10]]
        out.append("warning: rerail-farm: details: ~/.local/share/rerail-farm/diagnose (RERAIL_FARM_QUIET=1 silences this)")
        sys.stderr.write("\n".join(out) + "\n")
        sys.stderr.flush()


def wrapper(rustc, args):
    """cargo's RUSTC_WRAPPER."""
    env = dict(os.environ)
    crate = value(args, "--crate-name")
    if crate is None or not os.path.exists(SCCACHE):
        os.execv(rustc, [rustc] + args)
    out_dir = value(args, "--out-dir")
    checkout = checkout_of(out_dir or os.getcwd()) or checkout_of(os.getcwd())
    if not is_rerail(checkout):
        # Not Rerail's (another project, or a registry crate built outside any checkout): plain
        # sccache, as before the farm.
        plain = os.path.join(HOME, ".cargo/bin/sccache")
        if os.path.exists(plain):
            os.execv(plain, [plain, rustc] + args)
        os.execv(rustc, [rustc] + args)
    # Not cargo's probes (`--print`, crate `___`): cargo keeps their output, a failure included, in
    # `target/.rustc_info.json`, and would replay a refusal after its cause was gone.
    if crate != "___" and not any(a == "--print" or a.startswith("--print=") for a in args):
        canonical(crate)
    join(checkout)
    target = target_of(out_dir)
    if target and crate != "___":
        tidy(target, checkout)
        advise(checkout, rustc)
        try:
            note_variant(checkout, args, out_dir, crate)
        except (OSError, ValueError, KeyError):
            pass  # never fail a compile over its bookkeeping
    try:
        record_call(args, out_dir, crate, env)
    except (OSError, ValueError):
        pass  # never fail a compile over its bookkeeping
    args = args + same_in_every_checkout(args, out_dir, crate)
    stripped, inc = without_incremental(args)
    if inc is not None:
        marker = hot_marker(out_dir or "", crate, codegen(args, "extra-filename"))
        try:
            hot = time.time() - os.stat(marker).st_mtime < HOT_SECONDS
        except OSError:
            hot = False
        if hot:
            log(f"{crate}: hot, incremental here")
            # Still being edited: the window runs from its last compile, not its first miss.
            try:
                os.utime(marker)
            except OSError:
                pass
            # As sccache would run it (`sccache_remaps`), so its incremental state serves both ways.
            # Under clippy, `rustc` is clippy-driver and the first argument rustc's path, which
            # clippy-driver drops only in first place: the remaps go after it, or the path is read
            # as a second input file.
            lead = args[:1] if args and os.path.basename(args[0]).startswith("rustc") else []
            os.execv(rustc, [rustc] + lead + sccache_remaps(os.getcwd(), out_dir, basedirs()) + args[len(lead):])
        env["RERAIL_FARM_INCREMENTAL"] = inc
        env["RERAIL_FARM_HOT"] = marker
        args = stripped
    # sccache hashes every CARGO_ variable; rustc reads neither of these, and each names a place.
    for k in ("CARGO_TARGET_DIR", "CARGO_BUILD_TARGET_DIR"):
        env.pop(k, None)
    sccache_env(env)
    # A program cargo runs (a build script, a binary, a test harness) gets a file of its own on Linux
    # (`fresh_inode`); macOS has no "Text file busy". The compile keeps cargo's jobserver descriptors
    # (`CARGO_MAKEFLAGS` names them), as the exec below does.
    if sys.platform != "darwin" and "bin" in linked_types(args) and out_dir:
        code = subprocess.run([SCCACHE, shim(rustc)] + args, env=env, close_fds=False).returncode
        if code == 0:
            fresh_inode(os.path.join(out_dir, crate + (codegen(args, "extra-filename") or "")))
        sys.exit(code)
    os.execve(SCCACHE, [SCCACHE, shim(rustc)] + args, env)


# What every Rerail build on this machine has in its environment (`setup` writes it into
# ~/.cargo/config.toml, forced): a build that differs would rerun build scripts and key its crates
# apart from every other worktree's (README.md, "One configuration").
CANONICAL = {"CC": os.path.join(SHARE, "farm-cc"), "CXX": os.path.join(SHARE, "farm-c++"), "SOURCE_DATE_EPOCH": "0"}
# What none has: each changes what a build script builds, so a build with it rebuilds them and every
# crate above them, and its outputs are cached apart. (JEMALLOC_OVERRIDE links another jemalloc
# than the one Cargo.lock names, which a version bump would not notice.)
FORBIDDEN = ("JEMALLOC_OVERRIDE", "AARCH64_APPLE_DARWIN_JEMALLOC_OVERRIDE")


def canonical(crate):
    """Refuses a Rerail compile whose environment is not the canonical one (CANONICAL, FORBIDDEN): it
    would not reuse what every other worktree compiled. `RERAIL_FARM_ANY_ENV=1` allows it, for an
    experiment that must differ."""
    if os.environ.get("RERAIL_FARM_ANY_ENV") == "1":
        return
    wrong = [f"{k}={os.environ.get(k)!r} (should be {v!r})" for k, v in CANONICAL.items() if os.environ.get(k) != v]
    wrong += [f"{k} is set" for k in FORBIDDEN if k in os.environ]
    if wrong:
        sys.stderr.write(
            f"error: rerail-farm: {crate}: this build's environment is not the machine's canonical one, so it would not "
            f"reuse what the other worktrees compiled: {'; '.join(wrong)}. The values come from ~/.cargo/config.toml "
            "(scripts/build/farm/setup writes it); do not export them in a script. RERAIL_FARM_ANY_ENV=1 allows a build "
            "that must differ (scripts/build/farm/README.md, \"One configuration\").\n")
        sys.exit(1)


def cc(argv0, args):
    """`farm-cc` and `farm-c++`, the C and C++ compilers of build scripts (`CC`, `CXX`): clang through
    the farm's sccache, so a build script's C (SQLite, tree-sitter's grammars, simdjson) is compiled
    once for every target directory and worktree, not once per target directory."""
    if sys.platform == "darwin":
        compiler = "/usr/bin/clang++" if os.path.basename(argv0).endswith("++") else "/usr/bin/clang"
    else:
        # What the `cc` crate runs without `CC`: the system's compiler for this machine's target;
        # clang, which cross-compiles, for another (one with no `CC_<target>` or `TARGET_CC`: wasm).
        cross = os.environ.get("TARGET", os.environ.get("HOST")) != os.environ.get("HOST")
        cxx = os.path.basename(argv0).endswith("++")
        compiler = ("/usr/bin/clang++" if cxx else "/usr/bin/clang") if cross else ("/usr/bin/c++" if cxx else "/usr/bin/cc")
    if not os.path.exists(SCCACHE):
        os.execv(compiler, [compiler] + args)
    checkout = checkout_of(os.environ.get("OUT_DIR") or os.getcwd()) or checkout_of(os.getcwd())
    if not is_rerail(checkout):
        os.execv(compiler, [compiler] + args)
    join(checkout)
    env = sccache_env(dict(os.environ))
    for k in ("CARGO_TARGET_DIR", "CARGO_BUILD_TARGET_DIR"):
        env.pop(k, None)
    os.execve(SCCACHE, [SCCACHE, compiler] + args, env)


# ---- a miss


# The local configuration (README.md, "Configuration"): never in git. Its keys, with their defaults:
DEFAULTS = {
    "hosts": [],
    # Under `min_free_gb` free, the farm frees its own data on a host at once (`free_host`), and says
    # so when that is not enough; the host stays in use down to `floor_free_gb`, which is left to the
    # host's own work.
    "min_free_gb": 40,
    "floor_free_gb": 20,
    # This Mac's floor: under it, Rerail's builds here go, least recently built first (free-local).
    "local_min_free_gb": 200,
    # The most a host's test targets hold together (GB): over it, the least recently used that no
    # command holds go (farm-agent, `keep_to_budget`).
    "max_target_gb": 150,
}
# How long a host's health is believed: an answer that it is usable, and the first wait after it was
# not (doubled each time it is still not, up to the last). The last was 30 minutes: hosts that
# had failed all evening at home stayed "unreachable" for half an hour at the office, while ssh
# reached them, and agents ran everything here (2026-11-18). Then it was 5 minutes, and a host that
# missed probes while this Mac was booting stayed out for minutes after it answered (2026-11-20):
# now 2. A change of this Mac's network ends a back-off at once too (`network_now`). A host is down
# only when two connections in a row fail (`probe`), never on one slow or lost probe.
HEALTHY_SECONDS = 30
DOWN_SECONDS = (30, 120)
# A host that answers, but over another link than its own (it fell back to WiFi), is tried again
# this often, not backed off: its own link may be back at any time (`recover`).
OFF_LINK_SECONDS = 60
# The throughput probe's size, and how often it is sent (it is the slowest part of the probe). The
# round trip is taken off its time: at 4 MB a session's start alone halved the rate seen.
PROBE_BYTES = 32 << 20
PROBE_SECONDS = 600
# How long a throughput measurement counts toward the link's best figure (`mbps_best`).
MBPS_MEMORY_SECONDS = 3600


def config_path():
    """The configuration file read: `$RERAIL_FARM_CONFIG`, else `~/.config/rerail-farm/farm.json`, else
    the older `hosts.json` (a bare list of hosts); None when there is none."""
    path = os.environ.get("RERAIL_FARM_CONFIG") or os.path.join(CONFIG, "farm.json")
    return next((p for p in (path, HOSTS) if os.path.exists(p)), None)


def config():
    """The farm's configuration (`config_path`). No file: no hosts, and everything runs here."""
    for p in filter(None, [config_path()]):
        try:
            data = json.load(open(p))
        except (OSError, ValueError):
            continue
        if isinstance(data, list):
            data = {"hosts": data}
        return dict(DEFAULTS, **data)
    return dict(DEFAULTS)


def hosts():
    return [h for h in config()["hosts"] if h.get("name")]


def host_os(host):
    """`host`'s system: "macos" (the default), "linux" or "windows" (`os` in the configuration). A
    Linux host runs test commands as a Linux build (test-remote), Relax runs (live-test-remote), and
    this Mac's compiles that need no macOS library (`linux_compiles`). A Windows host is a Windows
    PC's (or VM's) Windows side, reached through its WSL (`shares` the
    machine's Linux entry, `windows_dir` its farm directory on the Windows drive as WSL mounts
    it): test commands run there as a Windows build ("Windows hosts")."""
    return host.get("os", "macos")


# `uname -m`'s names, as test-remote's --arch takes them.
ARCHES = {"arm64": "arm64", "aarch64": "arm64", "x86_64": "x86_64", "amd64": "x86_64"}


def host_arch(host):
    """`host`'s CPU architecture ("arm64", "x86_64"), as its last health probe found it (`arch` in
    the configuration for one never probed: a guest not yet started); None when unknown. A Windows
    host's is its WSL's, the same machine's."""
    return read_json(state("health", host["name"]), {}).get("arch") or host.get("arch")


def host_memory_gb(host):
    """The memory a command on `host` has, in GB: a VM's own (a guest's is less than its machine's),
    from its last health probe (`memory_gb` in the configuration for one never probed); None when
    unknown. A Windows host's is its WSL VM's, under what Windows itself has."""
    return read_json(state("health", host["name"]), {}).get("memory_gb") or host.get("memory_gb")


# ---- a host's CPU: its model, its features under one set of names, its vector lengths
#
# Each health probe asks (`CPU_SCRIPT`), so a guest restarted on other hardware is seen at once; a
# stopped guest keeps what its last run found. test-remote's `--cpu-feature`, `features` and
# `status` read it, and a test-remote command gets it as RERAIL_FARM_CPU_* (`cpu_env`).

# One line: "cpu MODEL|FEATURES|SVE BYTES|SME BYTES". macOS: the hw.optional flags set to 1 (arm64's
# under `arm.`), the SME streaming length; Linux (and a Windows host, through its WSL): cpuinfo's
# flags or Features, each core type's model (big.LITTLE: "Cortex-X925+Cortex-A725"), the kernel's
# default SVE and SME lengths.
CPU_SCRIPT = {
    "macos": "echo \"cpu $(sysctl -n machdep.cpu.brand_string)|$(sysctl hw.optional 2>/dev/null | awk -F': ' '$2 == 1 {print $1}' | tr '\\n' ' ')||$(sysctl -n hw.optional.arm.sme_max_svl_b 2>/dev/null)\"",
    "linux": "echo \"cpu $(lscpu 2>/dev/null | awk -F': *' '/^Model name/ {print $2}' | grep -v '^-$' | paste -sd+ -)|$(grep -m1 -E '^(flags|Features)' /proc/cpuinfo | cut -d: -f2)|$(cat /proc/sys/abi/sve_default_vector_length 2>/dev/null)|$(cat /proc/sys/abi/sme_default_vector_length 2>/dev/null)\"",
}
# Linux's and macOS's names for one feature, as the farm names it (Linux x86's names otherwise).
CPU_ALIASES = {"asimd": "neon", "advsimd": "neon", "asimdhp": "fp16", "asimddp": "dotprod", "asimdfhm": "fhm",
               "asimdrdm": "rdm", "fphp": "fp16", "advsimd_hpfpcvt": "fp16_cvt"}
# The vector units, in the order `vector_summary` names them.
VECTOR_FEATURES = ["sse4_2", "avx", "avx2", "fma", "f16c", "avx_vnni", "avx512f", "avx512bw", "avx512vl",
                   "avx512_vnni", "avx512_bf16", "avx512_fp16", "amx_tile", "neon", "fp16", "dotprod", "fhm",
                   "bf16", "i8mm", "sve", "sve2", "sme", "sme2"]


def parse_cpu(line):
    """The record of a CPU_SCRIPT line: {"model", "features", "sve_bytes", "sme_bytes"}, or None."""
    if not line.startswith("cpu "):
        return None
    parts = (line[4:].split("|") + ["", "", ""])[:4]
    features = set()
    for w in parts[1].split():
        if w.startswith("hw.optional."):
            w = w[len("hw.optional."):]
            if not w.startswith("arm."):
                continue  # macOS's older names (armv8_*, neon_*): the arm.* ones say the same
            w = w[4:]
            w = w[5:] if w.startswith("FEAT_") else w
        w = w.lower()
        features.add(CPU_ALIASES.get(w, w))
    return {"model": parts[0].strip() or None, "features": sorted(features),
            "sve_bytes": int(parts[2]) if parts[2].strip().isdigit() else None,
            "sme_bytes": int(parts[3]) if parts[3].strip().isdigit() else None}


def local_cpu():
    """This Mac's CPU record (as a host's), read once a day."""
    path = state("cpu-local.json")
    c = read_json(path, None)
    if c is None or time.time() - c.get("at", 0) > 86400:
        out = subprocess.run(["sh", "-c", CPU_SCRIPT["macos" if sys.platform == "darwin" else "linux"]],
                             capture_output=True, text=True, timeout=20).stdout.strip()
        c = dict(parse_cpu(out) or {}, at=time.time())
        write_json(path, c)
    return c


def host_cpu(host):
    """`host`'s CPU record (`parse_cpu`) from its last health probe (`cpu` in the configuration for
    one never probed), or {}."""
    return read_json(state("health", host["name"]), {}).get("cpu") or host.get("cpu") or {}


def vector_summary(cpu):
    """`cpu`'s vector units, in a few words: "neon, bf16, i8mm, sve2 (SVE 128-bit)"."""
    have = set(cpu.get("features") or [])
    words = [f for f in VECTOR_FEATURES if f in have]
    lengths = [f"{k} {cpu[k + '_bytes'] * 8}-bit" for k in ("sve", "sme") if cpu.get(k + "_bytes")]
    return ", ".join(words) + (f" ({', '.join(x.upper() for x in lengths).replace('-BIT', '-bit')})" if lengths else "") if words else ""


def cpu_env(cpu):
    """What a command is told of the CPU it runs on: RERAIL_FARM_CPU_MODEL, RERAIL_FARM_CPU_FEATURES
    (space-separated, the farm's names), RERAIL_FARM_SVE_BITS and RERAIL_FARM_SME_BITS (0: none)."""
    return {"RERAIL_FARM_CPU_MODEL": cpu.get("model") or "",
            "RERAIL_FARM_CPU_FEATURES": " ".join(cpu.get("features") or []),
            "RERAIL_FARM_SVE_BITS": str((cpu.get("sve_bytes") or 0) * 8),
            "RERAIL_FARM_SME_BITS": str((cpu.get("sme_bytes") or 0) * 8)}


def entry(name):
    """`name`'s configuration entry, or {} (a name ssh knows that the farm does not)."""
    return next((h for h in hosts() if h["name"] == name), {})


def bench_cores(name):
    """The job count `bench` rates `name` at: its cores as the farm counts them (the configuration's
    `cores`, SMT threads included; this Mac's logical CPUs for `local`), the load the farm gives it."""
    if name == "local":
        return os.cpu_count() or 8
    return int(entry(name).get("cores") or 8)


def bench_rating(name):
    """(jobs, seconds) of `name`'s compile benchmark (`bench`) at its own cores (`bench_cores`), else
    at the most jobs measured; None when it has not been measured. With SMT a host's 8-job time
    undersold it: the Ryzen 7 7735HS PC's Linux side took 46.4 s at 8 jobs and 34.6 s at its 16 (2026-11-22)."""
    runs = {int(j): x for j, x in read_json(state("bench", name + ".json"), {}).get("runs", {}).items()
            if x.get("s") is not None}
    if not runs:
        return None
    j = bench_cores(name) if bench_cores(name) in runs else max(runs)
    return j, runs[j]["s"]


def shared_base(host):
    """The entry whose test slots `host` takes (`shares`: one machine's Linux and Windows sides
    take one set of slots, whichever commands come), else `host` itself."""
    base = host.get("shares")
    return (entry(base) or host) if base else host


def read_json(path, default):
    try:
        return json.load(open(path))
    except (OSError, ValueError):
        return default


def write_json(path, data):
    tmp = f"{path}.{os.getpid()}.tmp"
    json.dump(data, open(tmp, "w"))
    os.replace(tmp, path)


def network_now():
    """This Mac's network, as its interfaces' addresses (`scutil --nwi`): another network (home, the
    office, a phone's hotspot) can reach hosts the last could not, so a host backed off on one is
    probed again on the next. Read at most every 10 s, shared by every process."""
    path = state("network")
    try:
        if time.time() - os.path.getmtime(path) < 10:
            return open(path).read()
    except OSError:
        pass
    try:
        out = subprocess.run(["scutil", "--nwi"], capture_output=True, text=True, timeout=5).stdout
    except (OSError, subprocess.TimeoutExpired):
        return ""
    net = " ".join(sorted(line.split(":", 1)[1].strip() for line in out.splitlines() if line.strip().startswith("address")))
    tmp = f"{path}.{os.getpid()}.tmp"
    open(tmp, "w").write(net)
    os.replace(tmp, path)
    return net


def mark_down(name, why):
    """Records that `name` failed in use (a test run's connection lost, its agent stopped, a file
    not written there): its health record is stale, so the next health check probes it at once, and
    it is down only if that probe fails too (`probe`: two connections). One lost connection on a
    host at a load of 127 had taken it out for a back-off while it answered (until farm 50)."""
    path = state("health", name)
    h = read_json(path, {})
    h.update(checked=0, down_until=0, suspect=why)
    write_json(path, h)
    log(f"{name}: checked again at once: {why}")


# Prints the host's interface an ssh connection came in on: the one holding the address it was
# reached at (the third word of $SSH_CONNECTION; a link-local one carries its zone).
ARRIVAL = ("s=$(echo $SSH_CONNECTION | cut -d' ' -f3); ifconfig | awk -v s=\"$s\" "
           "'/^[a-z]/ {i=$1; sub(\":$\", \"\", i)} $2==s || index($2, s \"%\")==1 {print i; exit}'")


# A link of less than this through ssh (MB/s, the best of the last hour) is slow: this Mac's compiles stay
# off it (each sends its crate's sources and the `.rmeta`s it reads, and waits on the round trip), a
# test command goes there after the hosts on fast links, and a checkout new to the host comes from
# GitHub there (mirror.py, `from_git`), not over the link.
FAST_MBPS = 20


def link_path(name):
    """How ssh reached `name` last (`connect`'s record): {"path": "bridge" | "lan" | "tailnet" | "via HOST"
    | "direct", "address", "interface", "at"}; {} for a host whose ssh entry does not use `connect`."""
    return read_json(state("paths", name), {})


def link_mbps(h):
    """The health record `h`'s throughput (the best of the last hour's, MB/s through ssh): 0 when the
    probe could not measure it in its 10 s, None when not measured."""
    return h.get("mbps_best") if h.get("mbps_best") is not None else h.get("mbps")


def slow_link(h):
    """Whether the health record `h` says its link is slow (under FAST_MBPS); unknown is not slow."""
    mbps = link_mbps(h)
    return mbps is not None and mbps < FAST_MBPS


def link_text(h):
    """The way to a host and its speed, for `status` and test-remote: "over the tailnet, 10.9 MB/s: a slow link"."""
    path = (h.get("path") or {}).get("path")
    way = {"bridge": "over the Thunderbolt bridge", "lan": "over the LAN" + (f" ({h['path'].get('interface')})" if (h.get("path") or {}).get("interface") else ""),
           "tailnet": "over the tailnet", "direct": "direct"}.get(path, f"through {path[4:]}" if path and path.startswith("via ") else None)
    mbps = link_mbps(h)
    speed = None if mbps is None else f"{mbps} MB/s" if mbps else "under 1 MB/s (not measurable in 10 s)"
    out = ", ".join(x for x in (way, speed) if x)
    return out + (": a slow link" if slow_link(h) else "")


def link_of(host):
    """The interface of `host` its farm traffic must arrive on (`link`; `link_match`, with a leading
    `%`, in older configurations), or None: any."""
    return (host.get("link") or host.get("link_match") or "").lstrip("%") or None


# The free disk macOS gives an important write: what is free and what it purges for it (Time
# Machine's hourly local snapshots, caches). df leaves that out: one host showed 19 GB free with
# 691 GB available, its snapshots holding a day of every file the farm had deleted, and was left
# out (2026-11-17). farm-agent's `free_gb` asks the same.
AVAILABLE_JS = ('ObjC.import("Foundation"); var r = Ref(); $.NSURL.fileURLWithPath($.NSHomeDirectory())'
                '.getResourceValueForKeyError(r, $.NSURLVolumeAvailableCapacityForImportantUsageKey, null); String(r[0].js)')


def probe(host, cfg, fell_back=False, recovered=False):
    """Asks `host` how it is, over ssh: its idle time, free disk, NFS mounts, the address it sees this
    machine connect from, then the round trip and (every PROBE_SECONDS) the link's throughput.
    Returns the health record, `ok` with `why` when not."""
    name = host["name"]
    previous = read_json(state("health", name), {})
    h = {"checked": time.time(), "ok": False, "failures": previous.get("failures", 0),
         "mbps": previous.get("mbps"), "mbps_at": previous.get("mbps_at", 0),
         "mbps_seen": [s for s in previous.get("mbps_seen", []) if time.time() - s[0] < MBPS_MEMORY_SECONDS],
         "arch": previous.get("arch"), "memory_gb": previous.get("memory_gb"), "cpu": previous.get("cpu")}
    if previous.get("route") != route(name):
        h["mbps"], h["mbps_at"], h["mbps_seen"] = None, 0, []  # another path: its throughput is not known
    # Free disk: what macOS gives an important write (AVAILABLE_JS), then statvfs's, in KB.
    available = shlex.quote(AVAILABLE_JS)
    # Linux: df alone (no purgeable space), no input to idle on (a server: never attended), the
    # interface that holds the address ssh arrived at, /proc's load, and NFS mounts by findmnt.
    linux = ('echo "$SSH_CONNECTION"; df -k "${RERAIL_FARM_WINDIR:-$HOME}" | tail -1 | awk \'{print $4}\'; echo 1000000000000000;'
             " s=$(echo $SSH_CONNECTION | cut -d' ' -f3); echo \"$(ip -o addr show | awk -v s=\"$s\" '{split($4, a, \"/\")} a[1]==s {print $2; exit}')\";"
             " a=$(head -1 /proc/stat); sleep 0.3; b=$(head -1 /proc/stat);"
             " echo \"$(cut -d' ' -f1 /proc/loadavg) busy=$(printf '%s\\n%s\\n' \"$a\" \"$b\" | awk '{i=$5+$6; t=0; for (k=2; k<=NF; k++) t+=$k;"
             " if (NR==1) {i0=i; t0=t} else print int(100*(1-(i-i0)/(t-t0)))}')\"; findmnt -rn -t nfs,nfs4 -o TARGET; true")
    script = linux if host_os(host) in ("linux", "windows") else ('echo "$SSH_CONNECTION"; echo "$(osascript -l JavaScript -e ' + available + ' 2>/dev/null) $(df -k "$HOME" | tail -1 | awk \'{print $4}\')";'
              " ioreg -c IOHIDSystem -d 4 | awk '/HIDIdleTime/ {print $NF; exit}'; echo \"$(" + ARRIVAL + ")\";"
              " echo \"$(sysctl -n vm.loadavg) busy=$(ps -A -o %cpu= | awk -v n=$(sysctl -n hw.logicalcpu) '{s+=$1} END {print int(s/n)}')\";"
              " mount -t nfs | sed 's/.* on \\(.*\\) (.*/\\1/'")
    if host.get("fleet"):
        # A node of Nera's job fleet (`"fleet": true`): the fleet's jobs are containers carrying `fleet.job`.
        # Counted first; docker may be outside a plain ssh command's PATH on a Mac.
        script = ('echo "fleet $(PATH=$PATH:/usr/local/bin:/opt/homebrew/bin:$HOME/.orbstack/bin '
                  'docker ps -q --filter label=fleet.job 2>/dev/null | wc -l)"; ' + script)
    # Its CPU architecture and memory (`host_arch`, `host_memory_gb`; test-remote's --arch and
    # --memory), first: a VM's own, which is what a command there gets.
    memory = "$(($(sysctl -n hw.memsize) / 1024))" if host_os(host) == "macos" else "$(awk '/^MemTotal:/ {print $2}' /proc/meminfo)"
    script = f'echo "hw $(uname -m) {memory}"; {CPU_SCRIPT["macos" if host_os(host) == "macos" else "linux"]}; ' + script
    # Asked twice before it counts as down, the second time with longer to answer: one lost or slow
    # connection (this Mac at a load of 90 can take seconds to start ssh) is not a host gone.
    for timeout in (10, 20):
        command = ssh(name, script, "health")
        if timeout > 10:
            # (ssh keeps an option's first value: this one, over ssh()'s 3 s)
            command = command[:1] + ["-o", "ConnectTimeout=10"] + command[1:]
        try:
            out = subprocess.run(command, capture_output=True, text=True, timeout=timeout)
        except subprocess.TimeoutExpired:
            out = None
        if out is not None and out.returncode == 0 and len(out.stdout.splitlines()) >= 5:
            break
    if out is None or out.returncode != 0 or len(out.stdout.splitlines()) < 5:
        if route(name) and not fell_back:
            # The address that reached it over its link is gone (it was renumbered, or the link
            # is down): back to what its name resolves to.
            set_route(name, None)
            return probe(host, cfg, fell_back=True, recovered=recovered)
        blocked = local_network_blocked(name)
        h["why"] = blocked or "unreachable (off, asleep, or off the network)"
        return h
    lines = out.stdout.splitlines()
    if lines and lines[0].startswith("hw "):
        words = lines.pop(0).split()
        if len(words) == 3 and words[2].isdigit():
            h["arch"] = ARCHES.get(words[1], words[1])
            h["memory_gb"] = round(int(words[2]) / (1 << 20))
    if lines and lines[0].startswith("cpu "):
        h["cpu"] = parse_cpu(lines.pop(0)) or h.get("cpu")
    fleet_jobs = None
    if lines and lines[0].startswith("fleet "):
        fleet_jobs = h["fleet_jobs"] = int(lines.pop(0).split()[1] or 0)
    client = h["client"] = (lines[0].split() or [""])[0]
    try:
        words = lines[1].split()
        h["df_free_gb"] = int(words[-1]) // (1 << 20)
        h["free_gb"] = int(float(words[0])) >> 30 if len(words) == 2 and float(words[0]) > 0 else h["df_free_gb"]
        h["idle_s"] = int(lines[2]) / 1e9
    except (ValueError, IndexError):
        h["why"] = "its answer could not be read"
        return h
    arrival = h["arrival"] = lines[3].strip()
    # The way ssh took (`connect`: the bridge, the LAN, the tailnet, through another host): another way
    # than the last probe's is another link, whose throughput is measured now, not taken from the last hour.
    h["path"] = link_path(name)
    if h["path"].get("path") != (previous.get("path") or {}).get("path"):
        h["mbps"], h["mbps_at"], h["mbps_seen"] = None, 0, []
    try:
        h["load"] = float(lines[4].strip("{} ").split()[0])
    except (ValueError, IndexError):
        h["load"] = None
    # How busy its CPUs are (percent of all of them): /proc/stat over 0.3 s on Linux, the processes'
    # recent CPU on a Mac. Not the load average: a Mac's counts threads waiting on I/O and
    # macOS's background work, and one about a third idle showed a load 31 over its cores.
    busy = re.search(r"busy=(\d+)", lines[4]) if len(lines) > 4 else None
    h["busy"] = min(int(busy.group(1)), 100) if busy else None
    h["mounts"] = [m for m in lines[5:] if m]
    # The round trip is the least of three: each starts an ssh process here, which a loaded Mac
    # delays by up to a few hundred ms, and that is not the link.
    rtts = []
    for _ in range(3):
        started = time.time()
        try:
            subprocess.run(ssh(name, "true", "health"), capture_output=True, timeout=5)
            rtts.append(round((time.time() - started) * 1000))
        except subprocess.TimeoutExpired:
            rtts.append(5000)
            break
    h["rtt_ms"] = min(rtts)
    link = link_of(host)
    if time.time() - h["mbps_at"] > PROBE_SECONDS:
        data = os.urandom(PROBE_BYTES)  # made before the clock starts: 70 ms on a loaded Mac
        # A plain pipe: `run(input=, capture_output=True)` writes stdin 512 bytes at a time while
        # it reads, and measured itself (57 MB/s where the pipe does 270).
        proc = subprocess.Popen(ssh(name, "cat >/dev/null", "health"), stdin=subprocess.PIPE,
                                stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        timer = threading.Timer(10, proc.kill)
        timer.start()
        started = time.time()
        try:
            proc.stdin.write(data)
            proc.stdin.close()
        except OSError:
            pass
        killed = proc.wait() != 0 and not timer.is_alive()
        timer.cancel()
        h["mbps"] = 0 if killed else round(PROBE_BYTES / (1 << 20) / max(time.time() - started - h["rtt_ms"] / 1000, 0.01), 1)
        h["mbps_at"] = time.time()
        h["mbps_seen"].append([h["mbps_at"], h["mbps"]])
    # The link's figure for ordering hosts: the best of the last hour's. Load on either machine only
    # ever lowers a measurement (a PC's 10 MB/s link read 4.6 to 10.5 in one afternoon), so one low
    # sample put a host behind every other until the next probe.
    h["mbps_best"] = max([s[1] for s in h["mbps_seen"]] + [h["mbps"] or 0])
    # Over a tunnel (Tailscale's utun, tailscale0): this Mac is away from the hosts' network, where
    # their own link cannot be had; the host is used as any remote one, its throughput ordering it.
    if tunnel(arrival):
        link = None
    # Off its link (its fast one is down, or not reached first): back onto it when it answers there, tried
    # each OFF_LINK_SECONDS, not at every probe (each try costs seconds when the link is down).
    h["recover_tried"] = previous.get("recover_tried", 0)
    if link and arrival != link and not recovered and time.time() - h["recover_tried"] > OFF_LINK_SECONDS:
        h["recover_tried"] = time.time()
        if recover(host, arrival):
            return probe(host, cfg, fell_back=fell_back, recovered=True)
    h["route"] = route(name)
    # Still off it: usable over the way it answers (farm 73; until then it was refused, and a host
    # whose cable was out sat unused while it answered at 40 MB/s). Its throughput orders it, and a
    # slow link keeps this Mac's compiles off it (`slow_link`).
    if link and arrival != link:
        h["off_link"] = f"off its link: reached over its {arrival or '?'}, not {link}"
    if fleet_jobs:
        h["why"] = (f"running {fleet_jobs} fleet job{'s' * (fleet_jobs > 1)}: the farm and the fleet are equals there, "
                    "and the farm starts nothing more until they end")
    elif h["free_gb"] < cfg["floor_free_gb"]:
        h["why"] = f"{h['free_gb']} GB free, under {cfg['floor_free_gb']}: {short_of_disk(host, h, cfg)}"
    # The round trip and throughput are never a refusal, only an order (test-remote puts the
    # faster links first). One sample of either is how busy both machines were scheduling ssh as
    # much as how fast the link is: a refusal on one took reachable hosts out for minutes, so
    # commands queued here at a load of 90 while those hosts sat idle (until farm 50).
    else:
        h["ok"], h["why"], h["failures"] = True, "", 0
        if h["free_gb"] < cfg["min_free_gb"]:
            h["short"] = f"{h['free_gb']} GB free, under {cfg['min_free_gb']}: {short_of_disk(host, h, cfg)}"
        elif h.get("df_free_gb", h["free_gb"]) < cfg["min_free_gb"]:
            # macOS counts what it would purge (Time Machine's local snapshots) as available, but a
            # plain write does not wait for it: the M3 Max showed 274 GB available with 0 by df, its Linux
            # guest's disk image failing every write (2026-11-27). So the farm frees there by df's
            # figure too, and its free step thins those snapshots (farm-agent's `free_space`).
            h["short"] = f"{h['df_free_gb']} GB free by df, under {cfg['min_free_gb']}: {short_of_disk(host, h, cfg)}"
    return h


# ---- a host short of disk
#
# Never a silent exclusion: the farm frees its own data there at once (farm-agent `free`), at most
# every FREE_SECONDS, and when the host is still short the user is told, on this machine's screen
# (at most every NOTIFY_SECONDS a host), how much of it the farm still holds.
FREE_SECONDS = 600
NOTIFY_SECONDS = 6 * 3600


def short_of_disk(host, h, cfg):
    """What is being done about `host` being short of disk (its health record `h`): starts freeing
    the farm's data there when that has not run in the last FREE_SECONDS, and says what the last
    pass found."""
    name = host["name"]
    last = read_json(state("freeing", name + ".json"), {})
    stamp = state("freeing", name + ".started")
    try:
        started = os.stat(stamp).st_mtime
    except OSError:
        started = 0
    if time.time() - started >= FREE_SECONDS:
        open(stamp, "w").close()
        try:
            subprocess.Popen([sys.executable, os.path.realpath(__file__), "free-host", name],
                             stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL,
                             stderr=open(state("freeing", name + ".err"), "a"), start_new_session=True)
        except OSError as e:
            return f"the farm's data there could not be freed: {e}"
        started = time.time()
    if last.get("at", 0) < started:
        return "freeing the farm's data there now"
    return (f"the farm freed {max(0, last['after_gb'] - last['before_gb']):.0f} GB there at "
            f"{time.strftime('%H:%M', time.localtime(last['at']))} and holds {last['farm_gb']:.0f} GB; "
            "the rest is the host's own")


def free_host(name):
    """`farm.py free-host NAME` (started by short_of_disk): runs farm-agent's `free` on the host,
    records what it did, tells the user when the host is still short, and probes it again."""
    host = next((h for h in hosts() if h["name"] == name), None)
    if host is None:
        return
    cfg = config()
    job = {"min_free_gb": cfg["min_free_gb"], "max_target_gb": host.get("max_target_gb", cfg["max_target_gb"])}
    text = cleaner()
    if text:
        job["cleaner"] = text
    try:
        out = subprocess.run(ssh(name, on_host("farm-agent") + " free", "free"), input=on_host_input("farm-agent", job),
                             capture_output=True, timeout=3600)
        result = json.loads(out.stdout.decode(errors="replace").strip().splitlines()[-1])
    except (subprocess.TimeoutExpired, OSError, ValueError, IndexError):
        return
    result["at"] = time.time()
    write_json(state("freeing", name + ".json"), result)
    if result["after_gb"] < cfg["min_free_gb"]:
        said = state("freeing", name + ".notified")
        try:
            recent = time.time() - os.stat(said).st_mtime < NOTIFY_SECONDS
        except OSError:
            recent = False
        if not recent:
            open(said, "w").close()
            usable_too = result["after_gb"] >= cfg["floor_free_gb"]
            notify(f"{name}: {result['after_gb']:.0f} GB free after the farm freed "
                   f"{max(0, result['after_gb'] - result['before_gb']):.0f} GB; the farm holds {result['farm_gb']:.0f} GB "
                   f"there, the rest is the host's own. "
                   + ("Still in use." if usable_too else f"Not used under {cfg['floor_free_gb']} GB free."))
    health(host, fresh=True)


def notify(message):
    """Shows `message` on this machine's screen (a notification), and logs it."""
    log(message)
    script = f"display notification {json.dumps(message)} with title \"Rerail build farm\""
    try:
        subprocess.run(["osascript", "-e", script], capture_output=True, timeout=10)
    except (OSError, subprocess.TimeoutExpired):
        pass


def health(host, fresh=False):
    """`host`'s health: probed at most every HEALTHY_SECONDS while usable, and after its back-off
    ends while not (`mark_down`, or a failed probe). One caller probes; the others read the last
    record meanwhile. `fresh` probes now."""
    name = host["name"]
    path = state("health", name)
    h = read_json(path, None)
    now = time.time()
    if shared_base(host).get("guest"):
        # A guest that is not running (guest.py): not usable, without a probe or a back-off; a
        # command that needs it starts it (`guest.request_start`).
        g = read_json(state("guests", shared_base(host)["name"] + ".json"), {})
        if g.get("state") in ("stopped", "starting", "stopping"):
            why = {"stopped": "a guest, stopped: it starts when a command needs it",
                   "starting": "a guest, starting", "stopping": "a guest, stopping"}[g["state"]]
            return dict(h or {}, ok=False, why=why + (f" ({g['why']})" if g.get("why") and g["state"] == "stopped" else ""),
                        guest=g["state"])
        if g.get("state") == "unknown" and g.get("why"):
            # Its provider did not answer (a cloud guest's gcloud signed out): that, not "unreachable".
            return dict(h or {}, ok=False, why=f"a guest, its state unknown: {g['why']}", guest="unknown")
    if h is not None and not fresh:
        if h.get("ok") and now - h.get("checked", 0) < HEALTHY_SECONDS:
            return h
        if not h.get("ok") and now < h.get("down_until", 0) and h.get("net", "") == network_now():
            return h
    lock = Lock(path + ".lock", blocking=fresh)
    if not lock.held:
        lock.release()
        return h or {"ok": False, "why": "not probed yet"}
    try:
        h = probe(host, config())
        if not h["ok"] and ("Local Network privacy" in h["why"] or h.get("fleet_jobs")):
            # (or the fleet's jobs: asked again each minute, the moment they may have ended)
            # Not the host: it is back the moment the permission is given, so no growing back-off.
            h["down_until"] = now + DOWN_SECONDS[0]
        elif not h["ok"]:
            h["failures"] = h.get("failures", 0) + 1
            h["down_until"] = now + min(DOWN_SECONDS[0] * 2 ** (h["failures"] - 1), DOWN_SECONDS[1])
        h["net"] = network_now()
        write_json(path, h)
        log(f"{name}: {'usable' if h['ok'] else 'not usable: ' + h['why']} ({h.get('rtt_ms')} ms, {h.get('mbps')} MB/s, {h.get('free_gb')} GB free)")
        return h
    finally:
        lock.release()


def spare(host):
    """The cores `host` has idle when last probed (`busy`; from the load average when an older
    probe has no `busy`). Only an order between hosts (a test command goes to the one with most to
    spare), never a refusal or a reason to wait."""
    h = health(host)
    if h.get("busy") is not None:
        return capacity(host) * (100 - h["busy"]) / 100
    return capacity(host) - (h.get("load") or 0)


def usable(kind=None):
    """The enabled hosts that are usable now, the most cores to spare first (`spare`: a host busy
    with its own work comes after an idle one with fewer cores); `kind` ("mirror", "tests") keeps
    those the configuration names for it."""
    out = []
    for host in hosts():
        if not host.get("enabled", True) or (kind and not host.get(kind, True)):
            continue
        # `by_name`: a host only a command naming it takes (`--host`; a billed cloud GPU, say); a
        # lease host is one too.
        if host.get("by_name") or is_lease_host(host):
            continue
        if health(host).get("ok"):
            out.append(host)
    return sorted(out, key=lambda h: -spare(h))


# ---- leases (farm 71): a benchmark host held by one checkout for hours
#
# A host whose entry has `"lease": true` runs only commands that name it (as `by_name`), and only one
# checkout's while its lease lasts: that checkout's benchmarks then meet no other checkout's work there,
# run after run. A command naming a free lease host takes its lease (LEASE_HOURS); `lease` takes,
# extends, lists and gives them back. A lease outlives its host's stops: a cloud guest still stops when
# idle, and the holder's next command starts it again. Nothing waits for a lease: a command of another
# checkout is refused at once, and told who holds it until when.

LEASE_HOURS = 4
LEASE_MAX_HOURS = 12


def is_lease_host(host):
    return bool(host.get("lease"))


def lease_path(name):
    return state("leases", f"{name}.json")


def lease(host):
    """`host`'s lease now, {"checkout", "since", "until"}, or None (none taken, or run out)."""
    held = read_json(lease_path(host["name"]), None)
    return held if held and held.get("until", 0) > time.time() else None


def take_lease(host, checkout, hours=None):
    """Takes `host`'s lease for `checkout`, or extends this checkout's to `hours` from now (at most
    LEASE_MAX_HOURS): (lease, None), or (None, why) when another checkout holds it."""
    hours = min(float(hours or LEASE_HOURS), LEASE_MAX_HOURS)
    lock = Lock(lease_path(host["name"]) + ".lock")
    try:
        held = lease(host)
        if held and held["checkout"] != checkout:
            return None, lease_why(host, held)
        now = time.time()
        new = {"checkout": checkout, "since": held["since"] if held else now, "until": now + hours * 3600}
        write_json(lease_path(host["name"]), new)
        if not held:
            # Its idle work stopped at once (farm 76), not at the watcher's next minute.
            import idle
            idle.hold_now(host["name"], "leased")
        return new, None
    finally:
        lock.release()


def give_back_lease(host, checkout=None):
    """Ends `host`'s lease: `checkout`'s only, or whoever's with None. Why not, or None."""
    lock = Lock(lease_path(host["name"]) + ".lock")
    try:
        held = lease(host)
        if held is None:
            return None
        if checkout is not None and held["checkout"] != checkout:
            return lease_why(host, held)
        os.unlink(lease_path(host["name"]))
        return None
    finally:
        lock.release()


def lease_why(host, held):
    return (f"{host['name']} is leased to {held['checkout']} until {time.strftime('%H:%M', time.localtime(held['until']))} "
            f"(scripts/build/farm/lease)")


def lease_for(host, checkout):
    """For a command of `checkout` naming `host`: (None, what to say) when it may run there, the
    lease taken first if `host` is a free lease host; (why not, None) when another checkout holds it."""
    if not is_lease_host(host):
        return None, None
    held = lease(host)
    if held and held["checkout"] == checkout:
        return None, f"{host['name']}: leased to this checkout until {time.strftime('%H:%M', time.localtime(held['until']))}"
    held, why = take_lease(host, checkout)
    if why:
        return why, None
    return None, (f"{host['name']}: leased to this checkout until {time.strftime('%H:%M', time.localtime(held['until']))} "
                  f"(a lease host runs one checkout's commands; `scripts/build/farm/lease --release {host['name']}` gives it back)")


def test_slots(host):
    """How many test commands `host` runs at once (`test-remote`): `test_slots` in the configuration,
    else a third of its cores. A targeted test run is mostly one big crate's compile, a few cores: one
    command at a time left a 16-core host mostly idle while others queued behind it for 25 minutes
    (2026-11-16)."""
    return max(1, int(host.get("test_slots") or host.get("cores", 3) // 3))


def cpu_share(host):
    """The jobs one test command may run at once on `host`: twice its cores over its test slots
    (at least 2). Each command's cargo and test runner get it (test-remote: CARGO_BUILD_JOBS,
    NEXTEST_TEST_THREADS, RUST_TEST_THREADS; rustc's codegen threads take cargo's job tokens), so
    a host full of commands runs about twice its cores, not each command's own: five commands on
    the 16-core M3 had run a load of 88 (2026-11-20)."""
    return max(2, 2 * host.get("cores", 4) // test_slots(host))


def free_test_slots(host):
    """How many of `host`'s test slots are free now."""
    n = 0
    for path in test_slot_paths(host["name"], host):
        lock = Lock(path, blocking=False)
        n += lock.held
        lock.release()
    return n


class SlotQueue:
    """A test command's place in the line for test slots (test-remote's `choose`): first come, first
    served. Each command that looks for a slot holds a ticket here, named by when it came, that
    lists the machines (`shared_base` names) it would take a slot of now. A slot of a machine is
    taken only by a command with fewer commands ahead of it that would take that machine than the
    machine has slots free: an earlier command runs first, whoever looks first after a slot frees.
    Every command had tried the slots every 2 s without a line, so on a busy host the first to look
    took each freed slot, and a command held to the M3 by `--host` waited 20 minutes while later
    ones ran there (2026-11-24).

    A ticket is held (flock) by its command, so one whose command is gone is found free and
    removed; it is made under another name and moved into the line already held."""

    def __init__(self, machines):
        self.dir = os.path.dirname(state("tests", "queue", "x"))
        self.name = f"{time.time_ns():020d}.{os.getpid()}"
        part = os.path.join(self.dir, f".{self.name}")
        self.f = open(part, "w")
        fcntl.flock(self.f, fcntl.LOCK_EX)
        self.machines = None
        self.update(machines)
        self.path = os.path.join(self.dir, self.name)
        os.rename(part, self.path)

    def update(self, machines):
        """The machines this command would take a slot of now."""
        machines = sorted(set(machines))
        if machines == self.machines:
            return
        self.machines = machines
        self.f.seek(0)
        self.f.truncate()
        self.f.write(json.dumps({"machines": machines}))
        self.f.flush()

    def ahead(self, machine):
        """How many commands still waiting came before this one and would take `machine`."""
        counts = self.counts()
        return counts.get(machine, 0) + counts.get("*", 0)

    def counts(self):
        """For each machine, how many commands still waiting came before this one and would take it."""
        counts = {}
        for name in sorted(os.listdir(self.dir)):
            if name.startswith("."):
                continue
            if name >= self.name:
                break
            path = os.path.join(self.dir, name)
            try:
                f = open(path)
            except OSError:
                continue
            with f:
                try:
                    fcntl.flock(f, fcntl.LOCK_SH | fcntl.LOCK_NB)
                except BlockingIOError:
                    # held: its command waits (read mid-rewrite: counted for every machine, "*")
                    try:
                        machines = json.loads(f.read())["machines"]
                    except (ValueError, KeyError, TypeError):
                        machines = ["*"]
                    for m in machines:
                        counts[m] = counts.get(m, 0) + 1
                    continue
                # free: its command is gone
                try:
                    os.unlink(path)
                except OSError:
                    pass
        return counts

    def leave(self):
        try:
            os.unlink(self.path)
        except OSError:
            pass
        self.f.close()


def test_slot_paths(name, host=None):
    """The lock files of `name`'s test slots: the machine's, which its Linux and Windows sides share
    (`shared_base`), so the commands queued decide how many of each run."""
    host = shared_base(host or entry(name) or {"name": name})
    return [state("tests", f"{host['name']}.{i}.lock") for i in range(test_slots(host))]


def capacity(host):
    """How many compiles `host` takes now: none while it is not usable (`health`); one per core while
    nobody has used it for 5 minutes, half as many while someone does. Not its load average: macOS's
    background work (Photos' and Spotlight's analysis) keeps that high on an idle machine, and runs
    at a priority every compile preempts."""
    h = health(host)
    if not h.get("ok"):
        return 0
    return host["cores"] if not attended(host, h) else host["cores"] // 2


def attended(host, h=None):
    """Whether a person uses `host` now: input in the last USER_IDLE_SECONDS. Never for a host the
    configuration marks `unattended` (a machine nobody sits at, whose input device reports
    touches on its own)."""
    if host.get("unattended"):
        return False
    return (h or health(host)).get("idle_s", 0) <= USER_IDLE_SECONDS


# The ssh connection a compile's calls go over: one master per slot, since sshd serves only so many
# sessions over one connection (MaxSessions, 10 by default) and refuses or stalls the rest.
CHANNEL = ["load"]


def route(host):
    """The address `recover` found reaching `host` over its own link, or None: its name, as ssh
    resolves it (over mDNS, whichever interface answers first)."""
    return read_json(state("route", host), {}).get("address")


def set_route(host, address, alias=None):
    """Records the address every ssh to `host` uses from now on (None: its name again), and closes
    the connections that went the other way, so nothing keeps using the slow link."""
    if address == route(host):
        return
    if address:
        write_json(state("route", host), {"address": address, "alias": alias})
    else:
        try:
            os.remove(state("route", host))
        except FileNotFoundError:
            pass
    close_masters(host)
    log(f"{host}: route {'over ' + address if address else 'by name'}")


def local_network_blocked(host):
    """Why `host` cannot be reached from this process when the network is not the cause, or None.
    macOS's Local Network privacy refuses an app's processes (and every program they start: ssh,
    nc) any connection to a local address, as "No route to host", while the host answers everyone
    else. So a connection that fails here so but succeeds when launchd starts it names the app."""
    g = dict(line.split(" ", 1) for line in subprocess.run(["ssh", "-G", host], capture_output=True, text=True)
             .stdout.splitlines() if " " in line)
    try:
        info = socket.getaddrinfo(g.get("hostname", host), 22, proto=socket.IPPROTO_TCP)
    except OSError:
        return None
    for family, _, _, _, sa in info[:4]:
        addr = f"{sa[0]}%{socket.if_indextoname(sa[3])}" if family == socket.AF_INET6 and sa[3] else sa[0]
        nc = ["/usr/bin/nc", "-v", "-z", "-G", "2", addr, str(g.get("port", 22))]
        try:
            here = subprocess.run(nc, capture_output=True, text=True, timeout=5)
        except subprocess.TimeoutExpired:
            continue
        if here.returncode == 0 or "No route to host" not in here.stderr:
            continue
        out = state("lnprobe", f"{os.getpid()}.txt")
        label = f"rerail-farm.lnprobe.{os.getpid()}"
        subprocess.run(["launchctl", "submit", "-l", label, "-o", out, "-e", out, "--"] + nc, capture_output=True)
        time.sleep(3)
        subprocess.run(["launchctl", "remove", label], capture_output=True)
        try:
            text = open(out).read()
            os.remove(out)
        except OSError:
            text = ""
        if "succeeded" in text:
            return (f"macOS's Local Network privacy blocks {responsible_app()} from local addresses (launchd reaches "
                    f"{host}): allow it in System Settings, Privacy & Security, Local Network")
    return None


def responsible_app():
    """The application this process runs under, for messages: the outermost .app among its
    ancestors (an interpreter's own bundle, Xcode's Python, is inside it)."""
    pid, found = os.getppid(), None
    for _ in range(40):
        out = subprocess.run(["ps", "-o", "ppid=,comm=", "-p", str(pid)], capture_output=True, text=True).stdout.strip()
        if not out:
            break
        ppid, comm = out.split(None, 1)
        m = re.search(r"/Applications/([^/]+)\.app/", comm)
        if m:
            found = m.group(1)
        pid = int(ppid)
        if pid <= 1:
            break
    return found or "this terminal's application"


def close_masters(host):
    """Ends every shared ssh connection to `host` (each channel's master); the next ssh connects
    anew. A command running over one keeps it until it ends."""
    directory = state("ssh", "x")[:-1]
    for f in os.listdir(directory):
        if f.startswith(host + "."):
            subprocess.run(["ssh", "-o", f"ControlPath={directory}{f}", "-O", "exit", host],
                           capture_output=True, timeout=5)


def ssh_alias(host):
    """What `host`'s key is recorded under (`HostKeyAlias`, else the address its name gives), so an
    ssh to another of its addresses checks the same key."""
    g = dict(line.split(" ", 1) for line in subprocess.run(["ssh", "-G", host], capture_output=True, text=True)
             .stdout.splitlines() if " " in line)
    return g.get("hostkeyalias") or g.get("hostname") or host


# The longest command sent over a shared connection (`ssh`).
SHARED_COMMAND_MOST = 16 << 10


def ssh(host, command, channel=None, address=None, alias=None):
    """The ssh command running `command` on `host`, over the channel's shared connection: to its
    route when it has one (or to `address`, unshared, to try one; its key checked as `alias`'s)."""
    r = read_json(state("route", host), {}) if address is None else {"address": address, "alias": alias}
    via = []
    if r.get("address"):
        via = ["-o", "HostName=" + r["address"].replace("%", "%%"), "-o", f"HostKeyAlias={r.get('alias') or ssh_alias(host)}"]
    if address is not None or len(command) > SHARED_COMMAND_MOST:
        # A long command (a job's, farm-agent `exec`) goes over a connection of its own: on macOS a shared one's
        # client sends it, then its stdin, stdout and stderr, down the master's socket, and while the command still
        # fills that socket passing them fails ("mm_send_fd: sendmsg(2): Message too long"), the run never started.
        shared = ["-o", "ControlPath=none"]
    else:
        # Each route has its own masters: one made over another link is never reused.
        control = state("ssh", f"{host}.{key(r.get('address') or '')[:6]}.{channel or CHANNEL[0]}")
        shared = ["-o", "ControlMaster=auto", "-o", f"ControlPath={control}", "-o", "ControlPersist=10m"]
    # A Windows host's builds are on its Windows drive, as its WSL mounts it (`windows_dir`): every
    # command there (the agent, the probe's free disk) is told.
    windows_dir = entry(host).get("windows_dir")
    if windows_dir:
        command = f"export RERAIL_FARM_WINDIR={shlex.quote(windows_dir)}; {command}"
    return ["ssh", "-o", "BatchMode=yes", "-o", "ConnectTimeout=3", "-o", "ServerAliveInterval=5",
            "-o", "ServerAliveCountMax=3"] + via + shared + [host, command]


def tunnel(interface):
    """Whether `interface` (a host's, the one an ssh connection arrived on) is a tunnel's: the tailnet's
    (Tailscale: `utun*` on macOS, `tailscale0` on Linux). ssh takes one only when the host's own
    network is out of reach (~/.ssh's ProxyCommand falls back to it away from home)."""
    return bool(interface) and (interface.startswith("utun") or interface.startswith("tailscale"))


def recover(host, arrival):
    """Finds a way back to `host` over its own link (`link_of`), when it answers over another (its
    `arrival` interface: it fell back to WiFi). Over the connection that works it lists its
    addresses on that link; each is tried (in parallel, 3 s to connect), and the first that arrives
    there becomes its route. False when none does: the link is down, and the next probe
    (OFF_LINK_SECONDS) tries again."""
    name, link = host["name"], link_of(host)
    try:
        out = subprocess.run(ssh(name, f"ifconfig {shlex.quote(link)}", "health"), capture_output=True, text=True, timeout=10)
    except subprocess.TimeoutExpired:
        return False
    v4, v6 = [], []
    for words in (line.split() for line in out.stdout.splitlines()):
        if len(words) > 1 and words[0] == "inet":
            v4.append(words[1])
        elif len(words) > 1 and words[0] == "inet6" and words[1].startswith("fe80"):
            # This machine's end of the link is most often named as the host's is.
            v6.append(words[1].split("%")[0] + "%" + link)
    candidates = v4 + v6
    if not candidates:
        return False
    alias = ssh_alias(name)

    def attempt(address):
        try:
            r = subprocess.run(ssh(name, ARRIVAL, address=address, alias=alias), capture_output=True, text=True, timeout=6)
        except subprocess.TimeoutExpired:
            return None
        return address if r.returncode == 0 and r.stdout.strip() == link else None

    with concurrent.futures.ThreadPoolExecutor(len(candidates)) as pool:
        found = next((a for a in pool.map(attempt, candidates) if a), None)
    if found:
        set_route(name, found, alias)
    return bool(found)


def on_host(script):
    """The command that runs this farm's `script` (farm-agent) on a host. Its text goes with the
    command, so a host needs nothing installed and a cleaned one still works: on the command's input,
    as its first line (`on_host_input`), which the caller writes before anything else.

    Never on the command line (farm 74): ssh hands a multiplexed command's request to the shared
    master over a Unix socket and then passes it its stdin, stdout and stderr. macOS shrinks that
    socket's send limit by what the master has not read yet (8 KB at most, `net.local.stream`), and
    refuses the descriptors outright when they no longer fit: `mm_send_fd: sendmsg(N): Message too
    long`, `send fds failed`, ssh exits 255. With the agent's 35 KB of text in the request (72 KB
    with test-remote's job), that happened whenever the master was slow to read: on a busy Mac,
    on every host."""
    boot = (f"import base64,sys,zlib;_i=sys.stdin.buffer;"
            f"exec(compile(zlib.decompress(base64.b64decode(_i.readline())),{script!r},'exec'))")
    return "exec /usr/bin/python3 -u -c " + shlex.quote(boot)


def on_host_input(script, job=None):
    """What a command of `on_host(script)` reads first: the script's text, compressed, on one line,
    then `job` (`exec`, `free`) as a line of JSON."""
    import base64, zlib
    here = os.path.join(os.path.dirname(os.path.realpath(__file__)), script)
    data = base64.b64encode(zlib.compress(open(here, "rb").read(), 9)) + b"\n"
    if job is not None:
        data += json.dumps(job).encode() + b"\n"
    return data


# ---- A host's own shared cache (farm 68; README, "A host's compile cache")
#
# A host's test-remote builds go through its own sccache, the farm's patched one, with the host's
# copies of every worktree as its basedirs: a checkout's first command there, or one after its target
# was pruned, takes the crates any checkout compiled there before (cold, the engine's tests took about
# 400 s on the M3). The wrapper is this machine's (`wrapper`), its functions sent as they are
# (`host_tool_text`): a crate edited in the last 2 hours compiles incrementally outside the cache, and a
# miss compiles incrementally too.
HOST_CACHE_PORT = "4229"
HOST_CACHE_GB = 30


def host_wrapper(rustc, args):
    """cargo's RUSTC_WRAPPER for a test-remote command on a host (farm-agent's `exec` sets it with
    RERAIL_FARM_HOST_DIR, the farm's directory there, and SCCACHE_BASEDIRS, the copies of the
    worktrees). cargo's probes run as they are."""
    here = os.environ["RERAIL_FARM_HOST_DIR"]
    sccache = os.path.join(here, "bin", "sccache")
    crate = value(args, "--crate-name")
    dirs = [d for d in os.environ.get("SCCACHE_BASEDIRS", "").split(":") if d]
    cwd = os.getcwd()
    inside = [d for d in dirs if cwd == d or cwd.startswith(d + os.sep)]
    if crate in (None, "___") or not os.path.exists(sccache) or \
            any(a == "--print" or a.startswith("--print=") for a in args):
        os.execv(rustc, [rustc] + args)
    env = dict(os.environ)
    out_dir = value(args, "--out-dir")
    args = args + same_in_every_checkout(args, out_dir, crate, max(inside, key=len) if inside else None)
    stripped, inc = without_incremental(args)
    if inc is not None:
        marker = os.path.join(here, "hot", key(out_dir or ""), crate + (codegen(args, "extra-filename") or ""))
        try:
            hot = time.time() - os.stat(marker).st_mtime < HOT_SECONDS
        except OSError:
            hot = False
        if hot:
            try:
                os.utime(marker)
            except OSError:
                pass
            lead = args[:1] if args and os.path.basename(args[0]).startswith("rustc") else []
            os.execv(rustc, [rustc] + lead + sccache_remaps(cwd, out_dir, set(dirs)) + args[len(lead):])
        os.makedirs(os.path.dirname(marker), exist_ok=True)
        env["RERAIL_FARM_INCREMENTAL"] = inc
        env["RERAIL_FARM_HOT"] = marker
        args = stripped
    for k in ("CARGO_TARGET_DIR", "CARGO_BUILD_TARGET_DIR"):
        env.pop(k, None)
    shim_rustc = host_shim(here, rustc)
    if sys.platform != "darwin" and "bin" in linked_types(args) and out_dir:
        code = subprocess.run([sccache, shim_rustc] + args, env=env, close_fds=False).returncode
        if code == 0:
            fresh_inode(os.path.join(out_dir, crate + (codegen(args, "extra-filename") or "")))
        sys.exit(code)
    os.execve(sccache, [sccache, shim_rustc] + args, env)


def host_shim(here, rustc):
    """The compiler a host's sccache is given for `rustc` (`shim`'s, in the host's farm directory)."""
    real = os.path.realpath(rustc)
    d = os.path.join(here, "bin", "shims", key(f"{real}:{os.stat(real).st_mtime_ns}"))
    path = os.path.join(d, "rustc")
    if not os.path.exists(path):
        os.makedirs(d, exist_ok=True)
        open(os.path.join(d, "real.tmp"), "w").write(rustc)
        os.replace(os.path.join(d, "real.tmp"), os.path.join(d, "real"))
        try:
            os.symlink(os.path.join(here, "bin", "rustc-wrapper"), path)
        except FileExistsError:
            pass
    return path


def host_miss(argv0, args):
    """The compiler a host's sccache runs (its shim): rustc, and on a miss of a crate cargo compiles
    incrementally, incrementally (its state then starts the next edit), the crate marked hot."""
    rustc = open(os.path.join(os.path.dirname(argv0), "real")).read().strip()
    for k in ("MAKEFLAGS", "MFLAGS", "CARGO_MAKEFLAGS"):
        os.environ.pop(k, None)
    inc = os.environ.pop("RERAIL_FARM_INCREMENTAL", None)
    marker = os.environ.pop("RERAIL_FARM_HOT", None)
    compile_ = value(args, "--crate-name") is not None and "link" in emits(args) and \
        not any(a == "--print" or a.startswith("--print=") for a in args)
    if compile_ and inc:
        if marker:
            open(marker, "w").close()
        args = args + ["-C", f"incremental={inc}"]
    os.execv(rustc, [rustc] + args)


def host_tool_text():
    """The host's `rustc-wrapper`: one script, cargo's wrapper and (run as a shim's `rustc`) the
    compiler sccache runs, from this file's own functions."""
    import inspect
    parts = [value, values, codegen, without_incremental, emits, linked_types, key, same_in_every_checkout,
             sccache_remaps, fresh_inode, host_wrapper, host_shim, host_miss]
    head = ("#!/usr/bin/python3\n\"\"\"The farm's compile cache on a host (farm.py, host_wrapper; written by farm-agent).\"\"\"\n"
            "import hashlib, os, shutil, subprocess, sys, time\n"
            f"HOT_SECONDS = {HOT_SECONDS}\nLINKED = {sorted(LINKED)!r}\nLINKED = set(LINKED)\n"
            "def checkout_of(path):\n    return None\n"
            "def log(message):\n    sys.stderr.write(f'rerail-farm: {message}\\n')\n")
    main = ("\nif os.path.basename(sys.argv[0]) == 'rustc':\n    host_miss(sys.argv[0], sys.argv[1:])\n"
            "else:\n    host_wrapper(sys.argv[1], sys.argv[2:])\n")
    return head + "\n\n".join(inspect.getsource(f) for f in parts) + main


def agent_exec(job):
    """The command that runs `job` with farm-agent on a host (test-remote, live-test-remote,
    quiet-run), and what the caller writes first to its input (`on_host`): the agent, then the job.
    The cleaner's text goes with it: once the command ends, the agent cleans the job's target
    directory with it (farm-agent, `clean`)."""
    text = cleaner()
    if text:
        job = dict(job, cleaner=text)
    guard = os.path.join(os.path.dirname(os.path.realpath(__file__)), "gpu-guard")
    if os.path.isfile(guard):
        # A Mac host's GPU watchdog: the agent starts it (farm-agent, `ensure_gpu_guard`).
        job = dict(job, gpu_guard=open(guard).read())
    job.setdefault("max_target_gb", config()["max_target_gb"])
    import base64, zlib
    job = {k: "z:" + base64.b64encode(zlib.compress(v.encode(), 9)).decode()
           if k in ("cleaner", "gpu_guard", "host_tool") and isinstance(v, str) else v for k, v in job.items()}
    return on_host("farm-agent") + " exec", on_host_input("farm-agent", job)


def cleaner():
    """clean-target's text (installed beside this file, or in the checkout), or None."""
    here = os.path.dirname(os.path.realpath(__file__))
    for c in (os.path.join(here, "clean-target"), os.path.join(here, "../../dev/clean-target")):
        if os.path.isfile(c):
            return open(c).read()
    return None


def remote_slot(args=(), rustc=""):
    """A free compile slot on a host, and its lock. Slots are taken in turn across the hosts (each
    one's first, then each one's second, ...), so every host works, not only the first listed: the
    Macs', then the Linux hosts' for a compile they can take (`linux_compiles`; `mac_compiles`
    false in the configuration keeps a Linux host to tests). `RERAIL_FARM_HOST=NAME` takes only
    that host's slots (scripts/build/farm/test-mac-compiles)."""
    if os.environ.get("RERAIL_FARM_LOCAL"):
        return None, None
    only = os.environ.get("RERAIL_FARM_HOST")
    linux = linux_compiles(args) and toolchain_of(rustc) is not None
    tiers = [[], []]
    for h in hosts():
        if not h.get("enabled", True) or (only and h["name"] != only):
            continue
        # Not over a slow link (farm 73): from elsewhere (the tailnet, through another host) a compile
        # there costs more than it saves. The health record as it is: no probe here.
        if not only and slow_link(read_json(state("health", h["name"]), {})):
            continue
        if host_os(h) == "macos":
            tiers[0].append((h, capacity(h)))
        elif host_os(h) == "linux" and linux and h.get("mac_compiles", True):
            tiers[1].append((h, capacity(h)))
    for open_hosts in tiers:
        for i in range(max((c for _, c in open_hosts), default=0)):
            for host, cap in open_hosts:
                if i >= cap:
                    continue
                lock = Lock(state("slots", f"{host['name']}.{i}"), blocking=False)
                if lock.held:
                    CHANNEL[0] = str(i)
                    lock.used()
                    return host, lock
                lock.release()
    return None, None



def local_slot():
    n = os.cpu_count() or 8
    while True:
        for i in range(n):
            lock = Lock(state("slots", f"local.{i}"), blocking=False)
            if lock.held:
                return lock
            lock.release()
        time.sleep(0.05)


def tracked(checkout):
    out = subprocess.run(["git", "-C", checkout, "ls-files", "--cached", "--others", "--exclude-standard"],
                         capture_output=True, text=True)
    return [n for n in out.stdout.splitlines() if n]


def remote(host, rustc, args, env, since):
    """Compiles on `host`, through the live mirror (README.md). False when anything failed, the
    compile included: the caller compiles here then, and only that run's output is shown. Logs why,
    and where the time went."""
    name = host["name"]
    cwd = os.getcwd()
    out_dir = os.path.abspath(value(args, "--out-dir"))
    crate, extra = value(args, "--crate-name"), codegen(args, "extra-filename") or ""
    times, mark = [], [time.time()]

    def lap(label):
        now = time.time()
        times.append(f"{label} {now - mark[0]:.2f}")
        mark[0] = now

    def give_up(why):
        log(f"{crate}: not on {name}: {why} ({', '.join(times)})")
        return False

    leak = leak_marker(crate, extra, args)
    if os.path.exists(leak):
        return give_up("its outputs name the host's farm root (an earlier compile there)")
    return run_mirror(host, rustc, args, env, cwd, out_dir, crate, since, lap, give_up, leak)


def leak_marker(crate, extra, args):
    """Marks a crate whose remote outputs named the host's farm root (farm-agent's code 71): it
    compiles here from then on. Keyed on its arguments, so another version of it is tried again."""
    return state("leaks", key(crate + extra + "\0" + "\0".join(args)))


def run_mirror(host, rustc, args, env, cwd, out_dir, crate, since, lap, give_up, leak):
    """Compiles on a host through the live mirror (`"mirror": true`, README; mirror.py): the daemon
    here sends what changed of what the compile may read, then the compile, over one connection
    to the host; its outputs come back on it. What it read (the dep-info's files) must be what is
    here; else this compile runs here."""
    import mirror
    # rustc hashes each source file's real path into its output, remapped or not: a crate compiled
    # from another path is other bytes, and every crate above it would key apart from the same
    # crate compiled here. So only a crate whose sources the host has at the same path compiles
    # there: one of cargo's registry or git checkouts, whose files are the same on every machine,
    # read in place from the host's own copy (checked file for file first: farm-agent, `same`).
    # A crate whose build script generated sources (OUT_DIR) would read them from the farm's root.
    if not any(cwd.startswith(p + "/") for p in IN_PLACE):
        return give_up("its sources are not cargo's registry's (a path of this machine's only)")
    # The host maps this machine's paths in the arguments by their normalized prefixes: one with a
    # `..` or `.` component (a CARGO_TARGET_DIR of `../tmp/x`) matched none, and rustc there was
    # handed this machine's own path, outside the farm's root (2026-11-17).
    if any(re.search(r"/\.\.?(/|$)", a) for a in args):
        return give_up("a path in its arguments has a `..` or `.` component")
    linux = host_os(host) == "linux"
    out = env.get("OUT_DIR")
    wrote_out = out and os.path.isdir(out) and os.listdir(out)
    if wrote_out and not linux:
        return give_up("its build script wrote OUT_DIR, which a compile there would read from another path")
    roots = [[out_dir, "deps"]]
    for d in values(args, "-L"):
        d = os.path.abspath(d.split("=", 1)[-1])
        if d != out_dir and d.startswith(HOME + "/") and os.path.isdir(d):
            roots.append([d, "top"])
    files = [os.path.abspath(e.split("=", 1)[1]) for e in values(args, "--extern") if "=" in e]
    extra = codegen(args, "extra-filename") or ""
    kinds = emits(args)
    outputs = [f"{crate}{extra}.d"] * ("dep-info" in kinds) + [f"lib{crate}{extra}.rmeta"] * ("metadata" in kinds) \
        + [f"lib{crate}{extra}.rlib"] * ("link" in kinds)
    if linux and not toolchain_of(rustc):
        return give_up("its rustc is no rustup toolchain's")
    pms = []
    if linux:
        for e in files:
            if e.endswith(".dylib"):
                calls, why = host_builds(e)
                if why:
                    return give_up(f"it loads a proc-macro the host cannot build: {why}")
                pms.append({"dylib": e, "calls": calls})
    run = {"cwd": cwd, "argv": [rustc] + args, "dirs": [out_dir], "inplace": [cwd],
           "outputs": [os.path.join(out_dir, o) for o in outputs],
           "depinfo": os.path.join(out_dir, f"{crate}{extra}.d") if "dep-info" in kinds else None,
           "env": {k: v for k, v in env.items() if k not in LOCAL_ONLY and not k.startswith(("SCCACHE_", "RERAIL_FARM_"))},
           # What the host keeps under its farm root, and maps there in the arguments and environment.
           "map": [r for r, _ in roots] + files,
           # The crates it links against, whose copies there are checked as its sources are: the
           # dep-info lists no `--extern`, and sccache keys the compile by this machine's copy. A
           # vendored crate keeps its file name across edits, so a host's older copy compiled a
           # crate against another version under this one's key (Q68: E0463 above it).
           "externs": files}
    if linux and any(not p.startswith(HOME + "/") for p in [out_dir] + files + [r for r, _ in roots]):
        return give_up("its outputs or dependencies are outside this machine's home, which the host's container does not hold")
    if linux:
        # In the host's container, at this Mac's paths, with the same toolchain's Linux rustc
        # (farm-agent, `xc`). Every path there is this Mac's, so the crate's sources and what its
        # build script wrote go with it (a crate is sent once a connection), and nothing is
        # read in place.
        run["xc"] = {"home": HOME, "toolchain": toolchain_of(rustc)}
        run["inplace"] = []
        roots.append([cwd, "tree"])
        if wrote_out:
            roots.append([os.path.abspath(out), "tree"])
        # The proc-macros it loads, as Linux libraries: built there from their sources (farm-agent,
        # `pm_build`), the SVH of this Mac's own put in.
        run["pm"] = pms
        for pm in pms:
            for rec in pm["calls"]:
                roots.append([rec["cwd"], "tree"])
                o = rec["env"].get("OUT_DIR")
                if o and os.path.isdir(o):
                    roots.append([o, "tree"])
    # (a staged output a compile that was given up left behind: never put in place)
    for o in run["outputs"]:
        for left in glob.glob(glob.escape(o) + ".farm-*"):
            try:
                os.unlink(left)
            except OSError:
                pass
    reply = mirror.compile({"host": host["name"], "since": since, "roots": roots, "files": files, "run": run})
    if reply is None:
        return give_up("the mirror daemon did not answer")
    # Its outputs wait beside their places (mirror.py, `staged`): moved in only once all of them came
    # and what it read is as it is here; else removed, and the compile runs here. A missing `.rmeta`
    # left the last compile's beside a new `.rlib`, and a compile above it failed with E0463 (Q377).
    staged = reply.get("staged") or {}

    def unstage():
        for to in staged.values():
            try:
                os.unlink(to)
            except OSError:
                pass
    t = reply.get("times", {})
    lap(f"sync {t.get('sync')} ({t.get('files')} files), compile {t.get('compile')}, mirror")
    if reply["code"] == 71:
        open(leak, "w").close()
    if reply["code"] != 0:
        unstage()
        return give_up(f"the compile failed ({reply['code']}): {reply.get('why', '')} {reply['stderr'][-400:]!r}")

    def here(path):
        try:
            st = os.stat(path)
            return [st.st_mtime_ns, st.st_size]
        except OSError:
            return None
    stale = [p for p, seen in reply["read"].items() if seen != "inplace" and seen != here(p)]
    if stale:
        unstage()
        return give_up(f"it read files that are not as they are here: {stale[:3]}")
    missing = [o for o in run["outputs"] if o not in staged]
    if missing:
        unstage()
        return give_up(f"not every output came back: {[os.path.basename(o) for o in missing]}")
    # The `.rmeta` last: cargo starts the crates above on it, and its `.rlib` is in place by then.
    for o in sorted(run["outputs"], key=lambda o: o.endswith(".rmeta")):
        os.replace(staged[o], o)
    sys.stdout.buffer.write(reply["stdout"].encode("latin-1"))
    sys.stderr.buffer.write(reply["stderr"].encode("latin-1"))
    log(f"{crate}: compiled on {host['name']}, mirror ({t.get('sync')} s sync, {t.get('compile')} s compile, {len(reply['read'])} read)")
    return True


def farm_rustc(argv0, args):
    """The compiler sccache runs: rustc itself, here or on another Mac."""
    since = time.time()
    try:
        rustc = open(os.path.join(os.path.dirname(argv0), "real")).read().strip()
    except OSError:
        rustc = os.path.join(HOME, ".cargo/bin/rustc")
    # The farm's sccache server runs this, not cargo: cargo's jobserver descriptors are not open
    # here, and rustc would warn on every crate ("failed to connect to jobserver").
    for k in ("MAKEFLAGS", "MFLAGS", "CARGO_MAKEFLAGS"):
        os.environ.pop(k, None)
    env = dict(os.environ)
    crate = value(args, "--crate-name")
    # sccache's own calls (`--print file-names`, `--emit=dep-info` to list the sources) are not the
    # compile: they run here, as they are.
    if crate is None or any(a == "--print" or a.startswith("--print=") for a in args) or "link" not in emits(args):
        os.execv(rustc, [rustc] + args)
    inc = env.pop("RERAIL_FARM_INCREMENTAL", None)
    marker = env.pop("RERAIL_FARM_HOT", None)
    if marker:
        open(marker, "w").close()
    # A workspace crate that missed is being edited: it compiles here, incrementally, so its next
    # edit starts from that state. Sent to a host, it compiled whole there (20 s for logic), and
    # again whole here on the next edit, with no state to start from.
    if inc:
        log(f"{crate}: missed, incremental here")
        local(rustc, args + ["-C", f"incremental={inc}"])
    if remote_eligible(args):
        host, lock = remote_slot(args, rustc)
        if not host:
            log(f"{crate}: no host has a free slot")
        if host:
            try:
                if remote(host, rustc, args, env, since):
                    sys.exit(0)
            finally:
                lock.release()
    log(f"{crate}: missed, here")
    local(rustc, args)


def local(rustc, args):
    """Compiles here, in one of this machine's slots: held by this process, since a lock does not
    survive an exec. A compile that fails on a stale library it links (`stale_externs`) has those
    rebuilt (`rebuild_extern`) and runs once more."""
    lock = local_slot()
    try:
        code, err = compile_here(rustc, args)
        rebuilt = [name for name in stale_externs(err, args) if rebuild_extern(rustc, name, args)]
        if code != 0 and rebuilt:
            code, err = compile_here(rustc, args)
    finally:
        lock.release()
    sys.stderr.buffer.write(err)
    sys.exit(code)


def compile_here(rustc, args):
    """rustc's exit status and its stderr (cargo's JSON diagnostics: written once the compile's fate
    is known, so a failure the farm repairs is not shown)."""
    p = subprocess.run([rustc] + args, stderr=subprocess.PIPE)
    return p.returncode, p.stderr


# rustc refusing a library it links: missing in effect (E0463, also when the file is there but was
# built against another version of a crate below it), built against another version of a crate
# (E0460, which names the library that depends on it), or by another rustc (E0514).
STALE_EXTERN = [re.compile(rb"can't find crate for `(\w+)`"),
                re.compile(rb"found possibly newer version of crate `\w+` which `(\w+)` depends on"),
                re.compile(rb"found crate `(\w+)` compiled by an incompatible version of rustc")]


def stale_externs(err, args):
    """The `--extern` crates of `args` that rustc's stderr `err` refused as built against other
    versions of what they link (2026-11-21: cranelift_frontend in a target, built against a
    cranelift_codegen since replaced under the same file name and cargo fingerprint, with a file time
    no newer than the frontend's: cargo saw both fresh)."""
    externs = {e.split("=", 1)[0] for e in values(args, "--extern") if "=" in e}
    found = []
    for pattern in STALE_EXTERN:
        for m in pattern.finditer(err):
            name = m.group(1).decode()
            if name in externs and name not in found:
                found.append(name)
    return found


def rebuild_extern(rustc, name, args, depth=0):
    """Compiles the library `--extern name=...` of `args` again, as it was compiled (its `calls`
    record), against the libraries there now, in place of the stale one; its own stale libraries
    first (a few levels). True when it was rebuilt."""
    path = next((os.path.abspath(e.split("=", 1)[1]) for e in values(args, "--extern") if e.split("=", 1)[0] == name), None)
    rec = read_json(state("calls", key(stem_of(path))), None) if path else None
    if rec is None or depth > 3:
        log(f"{name}: stale, and no record of its compile to repeat")
        return False
    run_env = dict(os.environ, **rec["env"])
    p = subprocess.run([rustc] + rec["args"], cwd=rec["cwd"], env=run_env, stderr=subprocess.PIPE)
    if p.returncode != 0:
        below = [n for n in stale_externs(p.stderr, rec["args"]) if rebuild_extern(rustc, n, rec["args"], depth + 1)]
        if below:
            p = subprocess.run([rustc] + rec["args"], cwd=rec["cwd"], env=run_env, stderr=subprocess.PIPE)
    ok = p.returncode == 0
    note = (f"{name}: {os.path.basename(path)} was built against another version of a crate it links "
            f"(same file name, same cargo fingerprint); {'compiled again here' if ok else 'compiling it again failed'}")
    log(note)
    with open(state("stale-externs.log"), "a") as f:
        f.write(f"{time.strftime('%Y-%m-%d %H:%M:%S')} {path}: {note}\n")
    sys.stderr.write(f"warning: rerail-farm: {note}\n")
    return ok


if __name__ == "__main__" and sys.argv[1:2] == ["free-host"]:
    free_host(sys.argv[2])
