"""Build the production parser test binary with LLVM edge counters in the parser and reader crates."""
import contextlib
import fcntl
import hashlib
import json
import os
from pathlib import Path
import platform
import select
import shutil
import signal
import subprocess
import sys
import tempfile
import threading
import time

ROOT = Path(__file__).resolve().parents[3]
TEST = "code_rule_dsl::tape::corpus_parity::generated::libfuzzer::source_and_tape"
FLAGS = ["-Cpasses=sancov-module", "-Cllvm-args=-sanitizer-coverage-level=3",
         "-Cllvm-args=-sanitizer-coverage-inline-8bit-counters", "-Cllvm-args=-sanitizer-coverage-pc-table",
         "-Cllvm-args=-sanitizer-coverage-trace-compares", "-Coverflow-checks=on"]
PACKAGES = sorted({"rerail-" + p.name.replace("_", "-") for p in (ROOT / "native/crates").glob("*_lean")}
                  - {"rerail-json-lean"} | {"rerail-rr-syntax", "rerail-json-aot", "rerail-kotlin-aot",
                  "rerail-python-aot", "rerail-rr-aot", "rerail-uglycl", "rerail-simdjson",
                  "rerail-lang-json", "rerail-lean-tapes", "rerail-tape-format", "rerail-reads",
                  "rerail-clif", "rerail-delta-core", "rerail-blocks", "rerail-section",
                  "rerail-program-image", "rerail-plan-base", "rerail-overlay", "rerail-forte"})
KEEP_CACHED_BINARIES = 2


class StopSignal:
    """Lock-free, signal-handler-safe stop flag backed by a non-blocking self-pipe.

    Unlike `threading.Event`, calling `.set()` from a Python signal handler can never
    self-deadlock if the main thread is interrupted inside `.wait()`.
    """

    def __init__(self):
        self._flag = False
        self.reason = None
        r_fd, w_fd = os.pipe()
        os.set_blocking(r_fd, False)
        os.set_blocking(w_fd, False)
        self._r = r_fd
        self._w = w_fd

    def is_set(self):
        return self._flag

    def set(self, reason=None):
        if reason is not None and self.reason is None:
            self.reason = reason
        self._flag = True
        w = self._w
        if w is not None:
            with contextlib.suppress(OSError):
                os.write(w, b"\x01")

    def wait(self, timeout=None):
        if self._flag:
            return True
        r = self._r
        if r is None:
            return self._flag
        deadline = None if timeout is None else time.monotonic() + max(0.0, timeout)
        while not self._flag:
            remaining = None if deadline is None else max(0.0, deadline - time.monotonic())
            if remaining == 0.0:
                break
            try:
                ready, _, _ = select.select([r], [], [], remaining)
            except InterruptedError:
                continue
            except (ValueError, OSError):
                break
            if ready:
                with contextlib.suppress(OSError):
                    os.read(r, 64)
            elif remaining is not None:
                break
        return self._flag

    def close(self):
        for attr in ("_w", "_r"):
            fd = getattr(self, attr, None)
            if fd is not None:
                setattr(self, attr, None)
                with contextlib.suppress(OSError):
                    os.close(fd)


def nice(*args, **kwargs):
    return subprocess.run(["nice", "-n", "19", *args], check=True, **kwargs)


def checkout_revision():
    if revision := os.environ.get("RERAIL_FUZZ_REVISION"):
        return revision
    result = subprocess.run(["git", "rev-parse", "HEAD"], cwd=ROOT, text=True, capture_output=True)
    return result.stdout.strip() if result.returncode == 0 else "unversioned"


def default_cache_dir():
    if override := os.environ.get("RERAIL_FUZZ_CACHE_DIR"):
        return Path(override).expanduser().resolve()
    key = hashlib.sha256(str(ROOT.resolve()).encode("utf-8")).hexdigest()[:12]
    return Path.home() / ".cache/rerail-parser-fuzz" / key


def _atomic_write(path, data):
    path.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.NamedTemporaryFile(dir=path.parent, prefix=".pending-", delete=False) as f:
        tmp = Path(f.name)
        try:
            f.write(data)
            f.flush()
            os.fsync(f.fileno())
            f.close()
            os.replace(tmp, path)
        finally:
            tmp.unlink(missing_ok=True)


def _atomic_copy_executable(src, dest):
    dest.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.NamedTemporaryFile(dir=dest.parent, prefix=".fuzzer-", delete=False) as f:
        tmp = Path(f.name)
        try:
            with src.open("rb") as inp:
                shutil.copyfileobj(inp, f, length=1024 * 1024)
            f.flush()
            os.fsync(f.fileno())
            f.close()
            os.chmod(tmp, 0o755)
            os.replace(tmp, dest)
        finally:
            tmp.unlink(missing_ok=True)


def _sha256_file(path):
    digest = hashlib.sha256()
    with path.open("rb") as f:
        while chunk := f.read(1024 * 1024):
            digest.update(chunk)
    return digest.hexdigest()


def load_cached_binary(cache_dir=None, *, allow_stale=False, literals=True, revision=None):
    """Return `(binary_path, metadata)` if a usable cached instrumented binary is ready."""
    cache = Path(cache_dir).expanduser().resolve() if cache_dir else default_cache_dir()
    manifest = cache / "current.json"
    if not manifest.is_file():
        return None
    try:
        meta = json.loads(manifest.read_bytes())
    except (OSError, ValueError):
        return None
    binary_str = meta.get("binary")
    if not binary_str:
        return None
    binary = Path(binary_str)
    if not binary.is_file() or not os.access(binary, os.X_OK):
        return None
    if literals and not meta.get("literals", False):
        return None
    current_rev = revision or checkout_revision()
    if not allow_stale and meta.get("revision") != current_rev:
        return None
    return binary, {**meta, "cached": True, "stale": meta.get("revision") != current_rev}


def _prune_old_binaries(bin_dir, keep_name):
    if not bin_dir.is_dir():
        return
    entries = []
    for path in bin_dir.iterdir():
        if not path.is_file() or path.name.startswith(".") or path.name == keep_name:
            continue
        with contextlib.suppress(OSError):
            entries.append((path.stat().st_mtime_ns, path))
    entries.sort(reverse=True)
    for _, old in entries[max(0, KEEP_CACHED_BINARIES - 1) :]:
        with contextlib.suppress(OSError):
            old.unlink()


def build_cached(cache_dir=None, *, literals=True, force=False, allow_stale=False, stop_event=None):
    """Build or reuse a persistent cached instrumented binary outside `target/`."""
    cache = Path(cache_dir).expanduser().resolve() if cache_dir else default_cache_dir()
    revision = checkout_revision()
    if not force:
        hit = load_cached_binary(cache, allow_stale=allow_stale, literals=literals, revision=revision)
        if hit is not None:
            return hit
    cache.mkdir(parents=True, exist_ok=True)
    lock_path = cache / ".build.lock"
    with lock_path.open("a+b") as lock_file:
        while True:
            try:
                fcntl.flock(lock_file.fileno(), fcntl.LOCK_EX | (fcntl.LOCK_NB if stop_event is not None else 0))
                break
            except BlockingIOError:
                if stop_event.wait(0.05):
                    return None, None
        try:
            if not force:
                hit = load_cached_binary(cache, allow_stale=allow_stale, literals=literals, revision=revision)
                if hit is not None:
                    return hit
            exe, meta = build(literals=literals, stop_event=stop_event)
            if exe is None:
                return None, None
            exe_sha = _sha256_file(exe)
            bin_dir = cache / "bin"
            dest = bin_dir / f"fuzzer-{revision[:12]}-{exe_sha[:12]}"
            if not dest.is_file():
                _atomic_copy_executable(exe, dest)
            _prune_old_binaries(bin_dir, dest.name)
            record = {
                **meta,
                "binary": str(dest),
                "binary_sha256": exe_sha,
                "revision": revision,
                "literals": bool(literals),
                "built_at": int(time.time()),
            }
            _atomic_write(cache / "current.json", json.dumps(record, indent=2).encode("utf-8"))
            return dest, {**record, "cached": False, "stale": False}
        finally:
            fcntl.flock(lock_file.fileno(), fcntl.LOCK_UN)


def runtime():
    if os.environ.get("LIBFUZZER_RUNTIME"):
        return Path(os.environ["LIBFUZZER_RUNTIME"]).resolve(strict=True)
    machine = {"arm64": "aarch64", "amd64": "x86_64"}.get(platform.machine().lower(), platform.machine().lower())
    darwin = sys.platform == "darwin"
    filename = "libclang_rt.fuzzer_no_main_osx.a" if darwin else f"libclang_rt.fuzzer_no_main-{machine}.a"
    dirs = []
    for clang in [shutil.which("clang"), "/opt/homebrew/opt/llvm/bin/clang", "/usr/local/opt/llvm/bin/clang"]:
        if clang and Path(clang).is_file():
            search = subprocess.check_output([clang, "-print-resource-dir"], text=True).strip()
            dirs.append(Path(search) / "lib" / ("darwin" if darwin else "linux"))
    dirs.extend(sorted(Path("/usr/lib").glob("llvm-*/lib/clang/*/lib/linux"), reverse=True))
    for directory in dirs:
        if (directory / filename).exists():
            return directory / filename
    if not shutil.which("apt-get"):
        raise SystemExit("Set LIBFUZZER_RUNTIME to the compiler-rt fuzzer_no_main archive for this machine.")
    cache = Path.home() / ".cache/rerail-parser-fuzz/llvm19"
    cache.mkdir(parents=True, exist_ok=True)
    archive = cache / filename
    if not archive.exists():
        last_err = None
        for pkg in ("libclang-rt-19-dev", "libclang-rt-20-dev", "libclang-rt-18-dev", "libclang-rt-17-dev"):
            with tempfile.TemporaryDirectory(dir=cache) as tmp:
                res = subprocess.run(
                    ["nice", "-n", "19", "apt-get", "download", pkg],
                    cwd=tmp,
                    stdout=sys.stderr,
                    stderr=sys.stderr,
                )
                if res.returncode != 0:
                    last_err = pkg
                    continue
                debs = list(Path(tmp).glob("*.deb"))
                if not debs:
                    continue
                nice("dpkg-deb", "-x", str(debs[0]), tmp)
                found = next(Path(tmp).rglob(filename), None)
                if found is not None:
                    found.replace(archive)
                    break
        if not archive.exists():
            raise SystemExit(
                f"Could not download {filename} via apt-get (last tried {last_err}). "
                "Set LIBFUZZER_RUNTIME to the compiler-rt fuzzer_no_main archive."
            )
    return archive


def build(*, literals=False, stop_event=None):
    if stop_event is not None and stop_event.is_set():
        return None, None
    lib = runtime()
    packages = PACKAGES
    if literals:
        packages = sorted(set(packages) | {"rerail-adapters", "rerail-facts-base", "rerail-lang-python",
                                          "rerail-lang-php", "rerail-lang-rust", "rerail-lang-ecma"})
    link = ["-Clink-arg=" + str(lib), "-Clink-arg=-l" + ("c++" if sys.platform == "darwin" else "stdc++"), "-Clink-arg=-lm"]
    command = ["nice", "-n", "19", "cargo", "-Z", "profile-rustflags"]
    for package in packages:
        command.extend(["--config", f"profile.test.package.{package}.rustflags=" + json.dumps(FLAGS + link)])
    # Its build script links the instrumented tape writer through rerail-ukl.
    command.extend(["--config", "profile.test.package.rerail-forest.rustflags=" + json.dumps(link)])
    final_flags = ["--cfg=rerail_libfuzzer", "-Coverflow-checks=on"] + link
    if sys.platform.startswith("linux"):
        # The instrumented test binary needs branch-range thunks on arm64.
        host = next(x[6:] for x in subprocess.check_output(["rustc", "-vV"], text=True).splitlines()
                    if x.startswith("host: "))
        sysroot = Path(subprocess.check_output(["rustc", "--print", "sysroot"], text=True).strip())
        lld = sysroot / "lib" / "rustlib" / host / "bin" / "gcc-ld"
        final_flags.extend(["-Clink-arg=-B" + str(lld), "-Clink-arg=-fuse-ld=lld"])
    command.extend(["--config", "profile.test.package.rerail-tests-tape.rustflags=" +
                    json.dumps(final_flags),
                    "test", "--locked", "--no-run", "-p", "rerail-tests-tape", "--lib",
                    "--features", "test-hooks", "--message-format=json-render-diagnostics"])
    # The pinned Cargo supports per-package rustflags behind this switch. Other crates keep
    # their ordinary build profiles and the farm keeps its configured compiler wrapper.
    env = dict(os.environ, RUSTC_BOOTSTRAP="1")
    exe = None
    with subprocess.Popen(command, cwd=ROOT / "native", env=env, stdout=subprocess.PIPE, text=True) as proc:
        done = threading.Event()
        if stop_event is not None:
            def watch():
                while not done.is_set():
                    if stop_event.wait(0.05):
                        if proc.poll() is None:
                            with contextlib.suppress(ProcessLookupError):
                                proc.terminate()
                            try:
                                proc.wait(timeout=1.0)
                            except subprocess.TimeoutExpired:
                                with contextlib.suppress(ProcessLookupError):
                                    proc.kill()
                        return

            watcher = threading.Thread(target=watch, daemon=True)
            watcher.start()
        try:
            for line in proc.stdout:
                try:
                    event = json.loads(line)
                except ValueError:
                    continue
                if event.get("executable") and event.get("target", {}).get("name") == "rerail_tests_tape":
                    exe = Path(event["executable"])
            rc = proc.wait()
        finally:
            done.set()
        if stop_event is not None and stop_event.is_set():
            return None, None
        if rc or not exe:
            raise SystemExit("Could not build the instrumented parser test.")
    if stop_event is not None and stop_event.is_set():
        return None, None
    listing = nice(str(exe), "--list", TEST, capture_output=True, text=True)
    if TEST + ": test" not in listing.stdout:
        raise SystemExit("The instrumented test is missing from the binary.")
    return exe, {"rustc": subprocess.check_output(["rustc", "-V"], text=True).strip(),
                 "runtime_sha256": hashlib.sha256(lib.read_bytes()).hexdigest(), "instrumented_crates": packages}


if __name__ == "__main__":
    exe, metadata = build()
    print(exe, metadata)
