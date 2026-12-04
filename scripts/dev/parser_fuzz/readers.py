"""Replay the coverage-guided tape corpus on CPU and device readers."""
import argparse
import os
from pathlib import Path
import subprocess

TARGETS = {
    "device": ("rerail-tape-format", "f16::tests::generated_trees_match_the_device_readers"),
    "rust": ("rerail-tape-format", "f16::tests::generated_trees_match_the_rust_and_compiled_readers"),
    "vector": ("rerail-ukl-vec", "tape_reads_tests::the_tapes_ukl_reads_are_its_rust_reads_in_every_format"),
}


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("reader", choices=TARGETS)
    cli.add_argument("corpus", type=Path)
    args = cli.parse_args()
    package, test = TARGETS[args.reader]
    command = ["nice", "-n", "19", "cargo", "test", "-q", "-p", package, "--lib", "--features",
               "test-hooks", "--", "--exact", test, "--nocapture"]
    if args.reader != "vector":
        command.append("--ignored")
    env = dict(os.environ, RERAIL_FUZZ_TAPE_CORPUS=str(args.corpus.resolve(strict=True)))
    raise SystemExit(subprocess.call(command, env=env, cwd=Path(__file__).resolve().parents[3] / "native"))
