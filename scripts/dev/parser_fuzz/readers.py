"""Replay the coverage-guided tape corpus on CPU and device readers."""
import argparse
import os
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory

TARGETS = {
    "device": ("rerail-tape-format", "f16::tests::generated_trees_match_the_device_readers"),
    "rust": ("rerail-tape-format", "f16::tests::generated_trees_match_the_rust_and_compiled_readers"),
    "vector": ("rerail-ukl-vec", "tape_reads_tests::the_tapes_ukl_reads_are_its_rust_reads_in_every_format"),
}


def large_shapes():
    return {
        "wide": b"l" * 8192,
        "deep": b"A" * 8192 + b"l" + b")" * 8192,
        "mixed": (b"A" * 32 + b"l" + b")" * 32) * 256,
    }


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("reader", choices=TARGETS)
    source = cli.add_mutually_exclusive_group(required=True)
    source.add_argument("corpus", type=Path, nargs="?")
    source.add_argument("--large-trees", action="store_true",
                        help="check wide, deep and mixed model trees with up to 8,449 nodes")
    args = cli.parse_args()
    package, test = TARGETS[args.reader]
    command = ["nice", "-n", "19", "cargo", "test", "-q", "-p", package, "--lib", "--features",
               "test-hooks", "--", "--exact", test, "--nocapture"]
    if args.reader != "vector":
        command.append("--ignored")
    with TemporaryDirectory() as tmp:
        corpus = args.corpus
        if args.large_trees:
            corpus = Path(tmp)
            for name, shape in large_shapes().items():
                (corpus / name).write_bytes(shape)
        env = dict(os.environ, RERAIL_FUZZ_TAPE_CORPUS=str(corpus.resolve(strict=True)))
        raise SystemExit(subprocess.call(command, env=env, cwd=Path(__file__).resolve().parents[3] / "native"))
