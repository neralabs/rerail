# scripts

Repository scripts, grouped by what they are for. Their tests live in `test/scripts/`.

- `build/`: steps of `npm run build` and `npm pack` (copy the UI, require cargo, repair SQLite, stamp plugin
  versions), and the documentation site GitHub Pages serves (`docs-site.mjs`, `npm run build:docs-site`: `docs/` as
  pages in `dist-docs-site/`, with each page's Markdown twin, `llms.txt` and the code rule's JSON Schema for agents;
  `.github/workflows/docs-site.yml` publishes it from the tag `latest` points at, with main's latest journey review).
- `check/`: the checks `npm run check` and `check:*` run, including the layer boundary lint
  (`check-boundaries.mjs`), the Windows checkout check (`check-windows-paths.mjs`: every tracked path short
  enough and named so Windows can check it out), the owned built-ins check (`check-owned-builtins.mjs`: one table of
  the Node built-ins only one module in `src/` may use, each in the module that makes it safe on Windows: child
  processes through `src/engine/child-process.ts`, which hides their windows and starts a program only by its
  absolute path; renames and links through `src/engine/file-replace.ts`, which retries a rename while another process
  holds the file and syncs a file to the disk before it puts the file in place (session records alone skip the sync,
  in `src/engine/storage/ledger-paths.ts`), and its own `renameWithRetry` outside the files the check's `LEFT_OUT`
  table names; in the modules that key records by a checkout path, realpath through
  `src/engine/catalog/checkout-control.ts`, which spells a Windows path as Git does; and `O_NOFOLLOW` through
  `src/engine/no-follow.ts`, which refuses a symlink on Windows too), the Git folder check
  (`check-git-folder-rules.mjs`: a `.git` file's `gitdir:` line and a `commondir` are read in `src/` only through
  `src/engine/git-guard/git-folder.ts`, which reads them as Git does, but in the files its `LEFT_OUT` table names), the folder removal check
  (`check-folder-removal.mjs`: tests remove the folders they make only through `test/support/platform/remove-folder.ts`,
  which names a process the test left running in one and waits out any other holder on Windows; it and the owned
  built-ins check read files through `source-files.mjs`, which parses them and lists the files Git would commit), the internal
  reference check (`check-internal-refs.mjs`: no internal ticket ID, and no `nera-` identifier outside its list of
  public ones, in a tracked path or text), the CI path filter check (`check-ci-paths.mjs`: every file the jobs `ci.yml`'s path filters skip import, from the entry
  points it lists, matches their filter), the licence allowlist, and the pre-commit check (`pre-commit.sh`: CI's lint
  and type-check job, before each commit, on the working tree merged into the local `origin/main` when the branch is
  behind it, as CI checks the pull request merged into main; `merged-checkout.mjs` makes that throwaway checkout).
  `merge_audit.py` lists what a merge dropped from either side (docs/merging.md): run it before committing a merge.
  `ci/native-test-legs.mjs` is CI's engine test run: the `rust-tests-build` job compiles the Rust test binaries once and
  checks that each test falls in exactly one leg, and each leg of the `rust` job runs them with its libtest filters.
  `ci/rust-selection.mjs` maps a pull request's changed files to the Rust packages whose tests it can affect, for
  the `changes` job.
- `deps/`: pins that follow a dependency (`sync-pins.mjs`, `npm run deps:sync`): the OMP host and its release digests
  follow the OMP SDK, the ast-grep differential test's reference follows the ast-grep CLI, and each Reviewer caller's
  `reviewer_ref` (`reviewer.yml`, `release-prep.yml`, `reviewer-check.yml`; `REVIEWER_CALLERS`) follows the commit its
  `uses:` pins. `.github/workflows/dependabot-pins.yml` runs it on Dependabot's npm pull requests; `npm run check`
  fails on drift.
- `dev/`: a development install from this checkout (`just rerail-dev`), its restore, nuke and smoke runs, the
  dashboard scenario launcher for design review (`ui-scenario.ts`, `just ui-scenario <scenario>`), and the pre-commit
  hook's installer (`install-git-hooks.mjs`, run by `npm install`'s `prepare`).
- `dsl/`: the code-rule DSL benchmark, data-layer rule inventory (`data_layer_rule_audit.py`), test survey
  (`data_layer_test_survey.py`), pytest recorder (`data_layer_record.py`, `--batch 1`, `--batch 2`, `--batch 3`, or `--batch 4`),
  batch-two analyzer adapters (`data_layer_batch_two.py`), supplemental probe recorder
  (`data_layer_probe_record.py`), and shared-suite recorder
  (`data_layer_suite_record.py`, `--batches 1,2,3,4` for forty candidates).
  Third-batch recording uses `data_layer_batch_three.py`; its probes use `data_layer_probe_three.py`.
  `data_layer_generate_batch_three.py` regenerates ten policy documents after verifying pinned source and artifacts.
  Fourth-batch recording uses `data_layer_batch_four.py`; its probes use `data_layer_probe_four.py`.
  `data_layer_generate_batch_four.py` regenerates its candidates; the fourth-batch report records unresolved gaps.
- `feedback/`: the weekly feedback digest (`digest.mjs`): a week's GitHub issues, rule misfires by kind, rule and pack,
  and the open backlog, as a page of the product team's Notion database. `.github/workflows/feedback-digest.yml` runs
  it every Monday; `--print` prints the digest instead.
- `generate/`: generators of committed engine and host data and the DSL reference page (manifest: `generate/README.md`).
- `host/`: real-host runs: OMP install, host smoke, lifecycle and auth checks, the Windows install smoke.
- `hotspots/`: the bug-fix heatmap (`hotspots.mjs`, `npm run report:hotspots`): where main's bug fixes landed in the
  last 21 days, as Markdown. A fix is a squashed pull request that adds a `.changelog/fixed-*` entry. It prints the
  code files and folders by the number of fixes that changed them (tests, generated and vendored files are not
  counted), then every fix with its commit and the listed files it changed. `--until <yyyy-mm-dd>` prints it as of a
  past day. It is the input of an architecture review: give it to a coding agent in a checkout of main and ask what in
  the architecture keeps producing these fixes, and for the proper architecture. `--branch` says whether a branch
  changes a refactor candidate, a file that at least 10 fixes changed when they were at least half of its pull
  requests, and names each with its latest fixes. It is the last step of a ticket (the pull request template and
  CONTRIBUTING.md, "Before you open a pull request", ask for it): a coding agent that gets a candidate tells the person
  it works for. `.github/workflows/hotspots.yml` runs it on each pull request (`--json`) and, when the pull request
  changes a candidate, posts the result as the neutral **Refactor candidates** check, with a notice on each such file;
  it never blocks a merge.
- `pack-data/`: the derivation of the packs' derived test data from their pins (`derive.ts`, `npm run fixtures:derive`),
  with one recipe per pack in `recipes/`, the runtimes it installs (`runtimes/`, `runtimes.ts`), the ESLint
  expected-findings helper the ESLint-based generators share (`eslint-expected.mjs`) and the renamer that writes the
  ECMA rename variants (`rename/`), and the writer of each tool's `provenance.json` and `LICENSES.md` the generators
  call last (`provenance.mjs`); a maintainer's sandbox and the bump workflow run it, never pull request CI.
- `perf/`: the nightly performance runner's infrastructure (benchmark/README.md, "Every night"): the CloudFormation
  stack `rerail-perf` (`perf-runner.yml`: the dedicated runner, the history bucket, the workflow's role) and the
  runner's set-up (`runner-setup.sh`, run as root over Session Manager).
- `release/`: the release. The Release pull request (`.github/workflows/release-pr.yml`): every package's version,
  core's when what it ships changed, and core's tag on merge. The rule packs' release
  (`.github/workflows/release-packs.yml`): which packs to release, the publish gate and packing, tagging each
  release before it is published, publishing under `latest`, putting a pack back, and the lockfile sync after
  `changeset version`. The dist-tag check after a publish,
  and the GitHub Release of each released version from its changelog section. The engine packages (`engine/`): the
  one table of the six `@neralabs/rerail-engine-<suffix>` packages core depends on, `pack`, which packs each from a
  built engine in `native/` and writes the manifest of what it packed (`engine-packages.json`), and core's pins on
  them (`packages.mjs`); and their part of a release (`release.mjs`): publishing the six and reading each one's
  integrity back from npm before core is published, naming them for the dist-tag steps, and refusing a retry that
  would rebuild engines npm already has. The shrinkwrap core ships (`shrinkwrap.mjs`, `shrinkwrap-pack.mjs`):
  `npm pack` writes it from `package-lock.json`, pins the engine packages of the folder `RERAIL_ENGINE_PACKAGES` names
  in it and in the packed `package.json`, and removes both afterwards, and the release checks the packed tarball
  against that folder before publishing (docs/release.md, "Engine packages" and "Shrinkwrap"). The release notes: core's section
  written from the entries pending in `.changelog/` and each pack's from its `pack.json` and pending changesets, both by
  change type, each pack rule by rule, and the check that every pending entry and changeset names its type, that a
  changeset under Added, Removed or Fixed opens with its rule, that an entry or changeset a
  pull request adds is written for the person upgrading, that no entry is written into `CHANGELOG.md` by hand, and that a release's section leads with a paragraph.
- `review/`: the guidance review (`just rerail-guidance-review`): every rule pack rule run on its examples and upstream
  fixtures, with the steer the coding agent reads, in a local page where each rule's guidance is approved or sent back
  with comments.
- `samples/`: the packs' real-code sample sets (`format.ts` says what one holds), a library API with no command: the
  sample model and archive (`samples.ts`), staging a set into `publish/samples/` (`pack.ts`), the checks the publish
  makes of staged samples (`publish.ts`), the clean-sample relevance selection (`relevance.ts`), the ESLint test set's
  conversion (`convert-eslint-test-set.ts`), and the recorded source licences with the `LICENSES.md` and `SAMPLES.md`
  they write (`licences.ts`; docs/upstream.md, "Samples").
- `s3/`: the packs' pack data archives in S3 (`pack-fixtures.mjs`: `npm run fixtures:pull` and `fixtures:stage`, the
  `pack`, `upload` and `confirm` steps of `.github/workflows/pack-data-publish.yml`, and `fixtures:push`, a
  maintainer's upload outside that workflow; `pack-data-publish.mjs`: that workflow's locks and comment; the canonical
  tar and lock format in `test-data-archive.mjs`; docs/upstream.md, "Publishing pack data"), with the messages its
  consumers give in Python (`pack_fixtures.py`).
- `ship/`: the shippability bar (`shipbar.ts`, `npm run bench:ship -- prepare|run|verdict …`): whether a candidate
  engine is no worse than main's on every rule pack main ships, as two verdicts, the candidate's packs as they ship
  (`packs/<pack>/rules`, the rules its `pack.json` lists) through the product's path (`product-run.ts`) and its shipped
  `.rerail` rules through `rerail-engine run-policies`. The benchmark is three slices per pack, always all three,
  candidate against main on the same pinned cores under the same memory and time caps, the side order alternating: A,
  all rules × all files (per corpus: its
  fixtures and the real-code corpus `corpora.json` pins, `--runs` times cold then warm); B, one rule × all files (per
  corpus, the empty rule set and every rule main ships that the candidate has, each alone, `--rule-runs` cold runs per
  side on a fresh store); C, all rules × one file (the largest, the median and a 5th-percentile file by bytes among the
  pack's source extensions in its real-code corpus, `--file-runs` times cold then warm). The bar (`verdict.ts`), per
  pack and slice: every figure at most 1.15 times main's median (A and C: wall, CPU and peak RSS, cold and warm; B: each
  rule's in-process compile + evaluate, counted only when still over after its confirmation runs and moved by at least
  20 ms, and the empty rule set's cold wall, load, compile and evaluate); findings no worse than main's (A: no lost true
  positive, no new false positive against the upstream recording; B: each rule's findings the same set on both sides;
  C: each file's the same set); every run main completes completed; every rule main ships runnable. Anything over the
  bar runs `--confirm` (3) more repetitions per side (a figure passing them is noisy: reported, not counted), and every
  failing item names the phase that moved (load, compile, evaluate, store or startup). A pack whose runs lack a slice is
  INCOMPLETE and never passes; a run narrowed by `--packs` or `--corpus` is PARTIAL, never PASS. The `.rerail` rules
  (`--candidates ships,rr`) are measured and judged in all three slices too: a rule's files are every `.rerail` of
  `packs/<pack>/rules/` whose `.policy` names the rule id (its document and its parts, which read their
  `rules/lib/` tables beside them), run together; in B each rule alone through
  `run-policies`, its time its net wall (its cold wall less the median of an empty policy's, run-policies reporting no
  phases) against main's compile + evaluate, its fixed cost the empty policy's cold wall. Their verdict on a pack counts
  toward the exit status only where the candidate's `docs/rule-syntax/packs/<pack>/equivalence.json`
  (`rerail.translation-equivalence/v1`, the translation suite's) says `equivalent: true`; on any other pack it is
  reported only and never fails the run. A pack's caps can be raised for
  both sides (`--pack-cap python=56G,14400`); a `.rerail` pack run that does not complete records how far it got and then
  runs in fixed chunks (`--rr-chunk`), whose summed figures the report labels chunked; each `.rerail` run records whether
  its policies ran combined or alone. `prepare` exports the baseline (a
  checkout, a git ref, or `release:<version>`: the source at its tag with the published package's prebuilt engines, so
  the baseline is never built) and the corpora anywhere; `run` measures on Linux (taskset, GNU time, a cgroup), macOS
  (`time -l`, no CPU affinity, a polled memory cap: `platform-watch.mjs`) or Windows (a job object: `platform-win.cs`), as
  `platform.ts` sets out, each run row naming how it was pinned, capped and measured and the box's and the idle sibling
  CPUs' load, signed in to AWS for the pack data; `run` and `verdict` write `report.json` (`report-model.ts`, schema
  `ship-no-ship/report/v2`) and `report.md` (`report.ts`): one row per pack with its three slices side by side (A's
  ratios; B's rule count, fixed cost, median and p95 rule ratio, rules over 1.15× counted and before the filter, over
  1.5×; C's three files), the findings per slice and the load, then each pack's slices, worst rules and raw runs behind
  `<details>`. Beside the gross figures, and never judged (`metric.ts`, `metric-report.ts`): each side's
  start-up (its empty rule set on the same corpus, `fixed.jsonl`), net time and net ratio, the product path's load /
  compile / evaluate phases (compile per rule, evaluate per rule per syntax node), the corpus's files, bytes, lines,
  tokens and engine node counts (`<out>/workload/`), and in slice B each rule's multiple of the pack's median rule.
  `fanout` (`fanout.ts`) runs the whole bar from the Mac over Linux hosts (`--hosts build-1,build-2`): prepare, plan
  (slice A by repetition, B by chunks of rules, C by file, no unit longer than about four minutes, longest first onto
  the least loaded host), sync with rsync over the remote shell (`ssh`, or another command taking `<host> <command>`
  through `--ssh` or `SHIPBAR_SSH`), build both sides once on the first host (with `--candidates ships,rr`, the
  candidate's `rerail-engine` too, each unit then timing every candidate) and copy the engines to the others, then
  on each host one `host` process started with `setsid nohup`, with a `work` process per 4-core set
  (`--workers 0-3/4-7/8-11/12-15`, each claiming units by an atomic mkdir, stores in `/dev/shm`), confirmation on the
  same host, and the hosts' runs pulled and merged into one report. The Mac only starts and polls (`--poll`); each
  phase's time is in `<out>/fanout/state.json`, and the command resumes where it stopped.
  `waits` (`waits.ts`, Linux) measures the waits a user experiences (W1–W8) on both checkouts through their built
  Claude Code hook, CLI and daemon, each side in its own fresh home: a session replayed from public git history
  (`waits-session.ts`, pinned in `waits.json`; `waits --prepare` builds it where the history is), first sessions,
  scans, daemon and CLI start-up, an upgrade's first session, status while an audit runs, and the step benchmarks'
  edit sequence in three shapes (`waits-steps.ts`). `waits-model.ts` judges them (distributions by the bootstrap CI of
  the p50 and p95 ratio, single waits by the median, absolute limits from `waits.json`) into the report's `waits`
  section, ids `wait/<W>/<scenario>`.
- `ship/translations.ts`: the translation suite (`npm run translations:check -- --pack <pack> | --packs a,b | --all`;
  the decisions in `translations-model.ts`): for each pack with JSON originals
  (`docs/rule-syntax/packs/<pack>/originals/<id>.json`; a pack whose rules were written in `.rerail` has none and is
  not checked), whether each rule's shipped translation (every `packs/<pack>/rules/*.rerail` whose `.policy` names the
  rule, run where it ships so its `#include "lib/…"` tables resolve) reports the same findings as its
  JSON original (through `product-run.ts`), compared per rule as sets of (rule, path, line, code), with the column where
  both sides give one, on the pack's examples, its recorded fixtures and its real-code corpora (`corpora.json`
  `translations[<pack>]`, else the benchmark's `packs[<pack>]`; a git corpus is exported and checked against its pin,
  `translations.ts pin <corpus>` pins one). A tool-call rule is compared on its examples as tool calls instead: the
  original through the runtime's matcher, the translation through `run-policies --tool-calls`, a finding the call.
  Each rule is `same`, `different` (counts and samples per corpus), `untranslated` or `failed` (the engine's
  message); `--out` gets each pack's JSON. A pack's
  `equivalence.json` declares its differences; one declaring `equivalent: true` fails the run when the run disagrees
  (docs/rule-syntax/packs/CONVENTIONS.md, "Checking against the original"); `--write-differences` rewrites the lists.
  CI's `translations` job runs it for the `rerail` pack.
- `ship/parity/parity.ts`: the parity checks (`npm run parity:check -- --pack <pack> | --packs a,b | --all [--checks …]`; the
  decisions in `parity/parity-model.ts`, where a pack's originals and translations are in `parity/parity-layout.ts`): what the
  translation suite does not compare, each pack's `.rerail` rules against their JSON originals. `conformance` scores
  the pack's upstream cases both ways (conformance/languages, every fixture unit and judged sample a case); `messages`
  and `fixes` compare the findings both sides report at one place on the suite's corpora, the fixes applied to their
  files and each non-equal result checked (it parses, the rule no longer reports there); `options` checks every option
  an original declares is one its translation reads and runs both sides with each option at each of its values;
  `metadata`, `suppression` and `lintConfig` compare the two sides' catalogs (`readRuleCatalog`), their ports'
  suppression names, and set-up's reading of a repository's lint configs that name every ported rule. Both sides run
  through `product-run.ts`. Each difference must be listed, right on the translation's side, in the pack's
  `docs/rule-syntax/packs/<pack>/parity.json` (decision 0723); `--record` rewrites the lists, `--out` gets each pack's
  JSON and Markdown.
- `upstream/`: the upstream release check (`releases.ts`, `npm run upstream:releases`) and the pin bump (`bump.ts`,
  `npm run upstream:bump`) the upstream workflows run (docs/upstream.md).
