"""Carry the starting state and results between this checkout and a farm host."""
import base64
import contextlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import zipfile

ROOT = Path(__file__).resolve().parents[3]
MARKER = b"RERAIL_FUZZ_ZIP "


def pack(archive, directory, prefix):
    for path in sorted(directory.rglob("*")):
        if path.is_file() and not path.is_symlink():
            archive.write(path, (prefix / path.relative_to(directory)).as_posix())
        elif path.is_dir() and not path.is_symlink():
            archive.write(path, (prefix / path.relative_to(directory)).as_posix() + "/")


def unpack(archive, directory):
    with zipfile.ZipFile(archive) as z:
        for entry in z.infolist():
            relative = Path(entry.filename)
            if relative.is_absolute() or ".." in relative.parts:
                raise ValueError("unexpected campaign archive entry")
            dest = directory / relative
            if entry.is_dir():
                dest.mkdir(parents=True, exist_ok=True)
                continue
            dest.parent.mkdir(parents=True, exist_ok=True)
            with z.open(entry) as source, dest.open("wb") as target:
                shutil.copyfileobj(source, target)


def worker(packet, options):
    with tempfile.TemporaryDirectory() as tmp:
        work = Path(tmp)
        if packet:
            unpack(ROOT / packet, work)
        out = work / "results"
        args = ["nice", "-n", "19", str(ROOT / "scripts/dev/fuzz-parsers"), "--out", str(out), *options["args"]]
        if options["extra"]:
            args.extend(["--additional-seeds", str(work / "extra")])
        if options["replay"]:
            args.extend(["--replay", str(work / "replay.input")])
        result = subprocess.run(args, cwd=ROOT, env={**os.environ, "RERAIL_FUZZ_REVISION": options["revision"]})
        if out.is_dir():
            archive = work / "result.zip"
            with zipfile.ZipFile(archive, "w", compression=zipfile.ZIP_DEFLATED) as z:
                pack(z, out, Path())
            with archive.open("rb") as f:
                while block := f.read(48 * 1024):
                    sys.stdout.buffer.write(MARKER + base64.b64encode(block) + b"\n")
            sys.stdout.buffer.flush()
        return result.returncode


def run(args):
    out = args.out.resolve()
    if not args.resume and out.exists() and any(out.iterdir()):
        raise SystemExit("Use an empty output directory for a new campaign.")
    if args.resume and not out.is_dir():
        raise SystemExit("The output directory for --resume does not exist.")
    argv = ["--runs", str(args.runs), "--other-runs", str(args.other_runs), "--seed", str(args.seed),
            "--max-len", str(args.max_len)]
    for d in args.dialect or []:
        argv.extend(["--dialect", d])
    if args.resume:
        argv.append("--resume")
    if args.prepare_only:
        argv.append("--prepare-only")
    options = dict(args=argv, extra=bool(args.additional_seeds), replay=bool(args.replay),
                   revision=subprocess.check_output(["git", "-C", str(ROOT), "rev-parse", "HEAD"], text=True).strip())
    with contextlib.ExitStack() as stack:
        packet = ""
        # A fresh farm checkout can contain the LFS pointer for the generated SQL parser.
        trees = ["--tree", str(ROOT / "native/grammars/tree-sitter-sql/src")]
        if args.resume or args.additional_seeds or args.replay:
            staging = ROOT / "tmp"
            staging.mkdir(exist_ok=True)
            transfer = Path(stack.enter_context(tempfile.TemporaryDirectory(dir=staging, prefix="fuzz-transfer-")))
            trees.extend(["--tree", str(transfer)])
            packet = str((transfer / "inputs.zip").relative_to(ROOT))
            with zipfile.ZipFile(ROOT / packet, "w", compression=zipfile.ZIP_DEFLATED) as z:
                if args.resume:
                    pack(z, out, Path("results"))
                if args.additional_seeds:
                    pack(z, args.additional_seeds.resolve(), Path("extra"))
                if args.replay:
                    z.write(args.replay.resolve(strict=True), "replay.input")
        command = ["nice", "-n", "19", str(ROOT / "scripts/dev/test-remote"), "--os", "linux", "--arch", args.farm_arch,
                   "--memory", "16", *trees, "--dir", ".", "--", "nice", "-n", "19", "python3",
                   "scripts/dev/parser_fuzz/farm.py", packet, json.dumps(options)]
        with tempfile.TemporaryFile() as bundle, subprocess.Popen(command, cwd=ROOT, stdout=subprocess.PIPE) as proc:
            for line in proc.stdout:
                if line.startswith(MARKER):
                    bundle.write(base64.b64decode(line[len(MARKER):].strip(), validate=True))
                else:
                    sys.stdout.buffer.write(line)
                    sys.stdout.buffer.flush()
            status = proc.wait()
            if bundle.tell():
                bundle.seek(0)
                out.mkdir(parents=True, exist_ok=True)
                unpack(bundle, out)
            elif status == 0:
                raise RuntimeError("Farm run returned no campaign archive.")
        return status


if __name__ == "__main__":
    sys.exit(worker(sys.argv[1], json.loads(sys.argv[2])))
