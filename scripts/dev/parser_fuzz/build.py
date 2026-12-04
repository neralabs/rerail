"""Build the production parser test binary with LLVM edge counters in the parser and reader crates."""
import hashlib
import json
import os
from pathlib import Path
import platform
import shutil
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[3]
TEST = "code_rule_dsl::tape::corpus_parity::generated::libfuzzer::source_and_tape"
FLAGS = ["-Cpasses=sancov-module", "-Cllvm-args=-sanitizer-coverage-level=3",
         "-Cllvm-args=-sanitizer-coverage-inline-8bit-counters", "-Cllvm-args=-sanitizer-coverage-pc-table",
         "-Cllvm-args=-sanitizer-coverage-trace-compares", "-Coverflow-checks=on"]
PACKAGES = sorted({"rerail-" + p.name.replace("_", "-") for p in (ROOT / "native/crates").glob("*_lean")}
                  - {"rerail-json-lean"} | {"rerail-rr-syntax", "rerail-json-aot", "rerail-kotlin-aot",
                  "rerail-python-aot", "rerail-rr-aot", "rerail-uglycl", "rerail-simdjson",
                  "rerail-lang-json", "rerail-lean-tapes", "rerail-tape-format", "rerail-reads", "rerail-forte"})


def nice(*args, **kwargs):
    return subprocess.run(["nice", "-n", "19", *args], check=True, **kwargs)


def runtime():
    if os.environ.get("LIBFUZZER_RUNTIME"):
        return Path(os.environ["LIBFUZZER_RUNTIME"]).resolve(strict=True)
    machine = {"arm64": "aarch64", "amd64": "x86_64"}.get(platform.machine().lower(), platform.machine().lower())
    darwin = sys.platform == "darwin"
    filename = "libclang_rt.fuzzer_no_main_osx.a" if darwin else f"libclang_rt.fuzzer_no_main-{machine}.a"
    dirs = []
    for clang in [shutil.which("clang"), "/opt/homebrew/opt/llvm/bin/clang"]:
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
        with tempfile.TemporaryDirectory(dir=cache) as tmp:
            nice("apt-get", "download", "libclang-rt-19-dev", cwd=tmp, stdout=sys.stderr)
            nice("dpkg-deb", "-x", str(next(Path(tmp).glob("*.deb"))), tmp)
            next(Path(tmp).rglob(filename)).replace(archive)
    return archive


def build(*, literals=False):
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
        for line in proc.stdout:
            event = json.loads(line)
            if event.get("executable") and event.get("target", {}).get("name") == "rerail_tests_tape":
                exe = Path(event["executable"])
        if proc.wait() or not exe:
            raise SystemExit("Could not build the instrumented parser test.")
    listing = nice(str(exe), "--list", TEST, capture_output=True, text=True)
    if TEST + ": test" not in listing.stdout:
        raise SystemExit("The instrumented test is missing from the binary.")
    return exe, {"rustc": subprocess.check_output(["rustc", "-V"], text=True).strip(),
                 "runtime_sha256": hashlib.sha256(lib.read_bytes()).hexdigest(), "instrumented_crates": packages}


if __name__ == "__main__":
    exe, metadata = build()
    print(exe, metadata)
