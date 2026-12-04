# Parser and tape fuzzing

Run these commands from the repository root. Use a fresh output directory for each campaign.

## Run the fuzzer

```sh
nice -n 19 scripts/dev/fuzz-parsers --out tmp/parser-fuzz --seed 19701
```

The default run covers the registered file, fragment, and literal parsers and the tape reader model. Rerail, Python, JSON, Java, and Rust run first. Each gets 10,000 executions. Each remaining target gets 2,000 executions. Use `--runs` and `--other-runs` to change these limits.

To run one target, add `--dialect java`, `--dialect fragment-jsx`, `--dialect literal-rustFormat`, or `--dialect tape`. Repeat the flag to select several targets.

To run on the build farm, add `--farm`. The default architecture is arm64. For the x86 JSON implementations, add `--farm-arch x86_64`.

```sh
nice -n 19 scripts/dev/fuzz-parsers --farm --out tmp/parser-fuzz --seed 19701
```

The farm runner returns the seeds, coverage corpus, findings, and logs to your output directory.
It also accepts `--resume`, `--replay`, and `--additional-seeds`.

The build uses the repository's Rust toolchain and LLVM's libFuzzer runtime. On Debian or Ubuntu, the runner can extract the runtime from the compiler-rt package into the user cache. On macOS, it checks the installed Clang resources, and Homebrew LLVM. To select an archive, set `LIBFUZZER_RUNTIME` to the path of the platform's `fuzzer_no_main` static archive.

## Seeds and replay

To inspect the starting corpus before the build, add `--prepare-only`. To add your own inputs, put them in a directory with one subdirectory per target. Pass the directory to `--additional-seeds`.

Each target keeps its starting inputs in `seeds/`. Its `seeds.json` records their origins, lengths, and SHA-256 hashes. The source catalog uses repository fixtures and source literals from parser tests. The tape model uses CPython and Blade Forte reference trees and tape block boundaries.

LibFuzzer saves inputs that add coverage in `corpus/`. To continue from that corpus, use the same output directory and a new random seed.

```sh
nice -n 19 scripts/dev/fuzz-parsers --out tmp/parser-fuzz --resume --seed 19702
```

Each run saves up to eight distinct disagreement inputs per target. Each input has a diagnostic. The runner replays each saved input in a new process and compares the diagnostic. To replay one manually, select its target and use a fresh output directory.

```sh
unzip -q benchmark/parser-fuzzing-findings.zip -d tmp/parser-findings
nice -n 19 scripts/dev/fuzz-parsers --farm --out tmp/parser-replay --dialect go --replay tmp/parser-findings/go/482b2e5f4c10158e8df065c99356dbdc57b772641b438017394576723ef4cabf.input
```

## What the results mean

LibFuzzer mutates corpus entries and uses LLVM edge counters and comparison feedback to select new inputs. The build records the instrumented Rust crates and runtime hash. Native C libraries and the generated Cranelift machine code run without Rust edge counters.

The source targets accept UTF-8 source text with tabs and line breaks. Each file target runs the production parser and checks all six persisted layouts. The checks compare restored node records and use an independent parser where available. The report counts inputs that the selected parser passes to tree-sitter. Fragment targets compare six layouts and check the span of each refused fragment. Literal targets compare the parser tree with the flat subtree reader.

The tape target treats its input as tree-shape instructions. It writes each tree in six layouts. It checks node codes, spans, parents, first children, and subtree boundaries against the model through both Rust and Cranelift readers.

Read `run-001.json` for execution counts, initial and final edge coverage, fallback counts, and replay results. Each target also keeps libFuzzer's log. A disagreement count measures executions. Several executions can expose the same defect.

Exit status 0 means the completed checks agreed. Status 1 reports a disagreement. Status 2 reports an incomplete target or a replay that produced a different diagnostic.


## Replay the tape corpus on more readers

Pass the tape target's `corpus/` directory to the reader test. The findings archive includes the tape corpus from the recorded run. Select `rust`, `vector`, or `device`. The device test requires a Metal or CUDA device.

```sh
nice -n 19 python3 scripts/dev/parser_fuzz/readers.py vector tmp/parser-fuzz/tape/corpus
nice -n 19 scripts/dev/test-remote --os macos --tree tmp/parser-fuzz/tape/corpus --dir . -- nice -n 19 python3 scripts/dev/parser_fuzz/readers.py device tmp/parser-fuzz/tape/corpus
```

The GPU runs cover six layouts. The CPU vector test checks five layouts at three byte offsets through the interpreter and JIT.

The compiled-parser tests take the Rerail, Python, Kotlin, and JSON corpora. The Bitlex tree grammar tests use the JSON corpus.

```sh
nice -n 19 scripts/dev/fuzz-compiled-parsers --campaign tmp/parser-fuzz
```
