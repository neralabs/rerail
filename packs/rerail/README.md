# Rerail rule pack: Rerail

Rules for working in this repository: they steer the coding agent toward the architecture and conventions Rerail has
written down (REVIEW.md, CONTEXT.md, `src/README.md`, `docs/`) and has broken before. Set-up offers the pack to any
repository with `.rerail` rule files or `packs/*/pack.json`; it is a `repository` pack, added for the whole repository (see
`docs/rule-packs.md`).

The pack ships 86 rules: 48 in Steer mode, which steer the coding agent in the session, and 38 in Log mode, which only
record. A Steer rule matches nothing on `main` today. A rule is in Log when code the maintainers merged still breaks
it, when the place the code should use does not exist yet, or when it should run a while before it steers. Each Log
rule's Gaps say which, and what has to land before it can steer. Every rule is a code rule but
`rerail-pack-data-through-publish`, a conversation rule on the commands the coding agent runs.

Install it with `rerail packs add rerail` (or `rerail packs add ./packs/rerail` from a checkout) to check `.rerail` rules, help port `0.2.x` packs to `0.3.0`, and enforce Rerail engine and repository invariants. Each rule was drafted with `rerail rules test` and
checked against the repository's history; legacy drafted cases sit in
[`fixtures/rerail/<rule id>.cases.json`](../../fixtures/rerail/), newer rules keep their cases and golden evaluation
corpora in S3 pack test data under [`packs/rerail/upstream/`](upstream/), and `test/cli/rerail-pack/` runs them. The history behind each rule is in [HISTORY.md](HISTORY.md), and the
drafts not shipped are in [candidates/README.md](candidates/README.md).

The repository pass of `rerail rules test` does not read hidden folders, so the counts it gives for the two workflow
rules, whose files are under `.github/`, come from a copy of the tree. Live checks read `.github/` as any other folder.

| Group | Rule | What it flags | Mode |
|---|---|---|---|
| Layering | `rerail-conformance-boundary` | Programs started in `conformance/` outside its command runner, and authoring code (recorders, expected-findings writers, pack-data imports) in it | Steer |
| Layering | `rerail-conformance-pinned-data` | Network calls and download or install programs in `conformance/` | Log |
| Layering | `rerail-host-sdk-imports` | A coding agent's SDK imported outside `src/hosts/` | Log |
| Layering | `rerail-language-branching` | Branching on a language, family or embedding outside its Engine Adapter | Log |
| Ownership | `rerail-command-sigil` | A command sigil decided in place, or a hard-coded `/rerail…` a Codex user reads | Steer |
| Ownership | `rerail-fixed-value-lists` | Hosts, audit values, rule modes or pack categories listed again instead of taken from their constant | Log |
| Ownership | `rerail-git-no-lazy-fetch` | Git started outside `src/engine/git.ts`, or without lazy fetch off | Steer |
| Ownership | `rerail-home-file-names` | A hand-kept list of the Rerail home's file names | Log |
| Ownership | `rerail-home-file-paths` | The home's `current`, `versions`, `update-state.json` or `bin` path joined by hand | Log |
| Ownership | `rerail-no-code-execution` | Pack matches or repository config run as code; npm pack installs that run scripts | Log |
| Ownership | `rerail-no-message-classification` | Failures told apart by message wording; steer text parsed back | Log |
| Ownership | `rerail-pack-package-names` | The `@neralabs/rerail-pack-` prefix spelled out in code | Steer |
| Ownership | `rerail-session-paths` | A session's storage root or model path resolved again outside `src/runtime/session-paths.ts` | Steer |
| Ownership | `rerail-start-state` | A start state derived outside `src/runtime/repository-start.ts` | Log |
| Ownership | `rerail-table-probes-in-storage` | Table or column probes of Rerail's database outside storage | Log |
| Ownership | `rerail-walk-limits` | A TypeScript repository walk's skipped folders or limits restated | Steer |
| Repository layout | `rerail-fixtures-root` | Rust reaching `fixtures/` by a relative path or the oracles variable | Steer |
| Repository layout | `rerail-generator-placement` | A file-writing script in `packs/` or `native/src/` beside its output | Steer |
| Repository layout | `rerail-pack-rule-test-placement` | A single pack rule's test outside `test/engine/code-rule/pack-rules/` | Steer |
| Repository layout | `rerail-rule-documents-in-packs` | A rule document or draft outside a pack's `rules/` or `candidates/` | Steer |
| Release and pack data | `rerail-pack-data-helper-copies` | An upstream generator's own copy of a shared pack-data helper, or its own working-directory fake | Log |
| Release and pack data | `rerail-pack-data-runtime-names` | A versioned runtime name written in a pack-data recipe | Steer |
| Release and pack data | `rerail-pack-data-through-publish` | Pack data uploaded to S3 from a workstation (a command, not code) | Steer |
| Release and pack data | `rerail-provenance-writers` | Licence and provenance records written or parsed outside their owners | Steer |
| Release and pack data | `rerail-workflow-script-facts` | Entry paths, shipped paths, tool-pack legs or pack-name tests hand-kept in workflows | Log |
| Release and pack data | `rerail-workflow-shared-conditions` | The release pull request skip repeated in one workflow | Log |
| Dashboard | `rerail-ui-api-precedence` | Setting precedence worked out in the dashboard | Log |
| Dashboard | `rerail-ui-color-tokens` | Raw colours in the dashboard, or a Nera token redefined | Steer |
| Dashboard | `rerail-ui-pure-modules` | Network, storage or DOM work in the dashboard's pure modules | Log |
| Native engine | `rerail-grammar-node-kinds` | Grammar node kinds named in shared engine code instead of on the family's Engine Adapter | Log |
| Native engine | `rerail-language-facts-from-registry` | Hand-kept lists of file suffixes or language names in shared engine code | Log |
| Native engine | `rerail-origin-ranges` | Ranges mapped by `host_range`/`host_span` instead of `Origin` | Log |
| Native engine | `rerail-store-reads-in-documents` | Content-store source or tape reads outside `workspace/documents.rs` | Log |
| Native engine | `rerail-walk-limits-native` | A Rust repository walk's skipped folders or limits restated | Log |
| Native engine | `rerail-no-address-as-integer` | A pointer or device address turned into an integer, arithmetic on a device address, or a hand-written `unsafe impl Pod` (decision 0749) | Log |
| Native engine | `rerail-no-address-in-kernels` | A pointer in a record a kernel reads from memory, or a kernel cast between a pointer and an integer (decision 0749) | Log |
| Rule authoring | `rr-removed-guest-relations` | Removed 0.2.x `guest`, `doc_role`, `doc_root` relations and `.guests` directives (decision 0431) | Steer |
| Rule authoring | `rr-legacy-place-relations` | Removed `src_line_lf`/`tape_line`/`split_line`/`lf_line` and untyped `line`/`col`/`source`/`src_line`/`first_token` reads (decision 0724) | Steer |
| Rule authoring | `rr-legacy-column-types` | Legacy `loc`/`span` column aliases and document columns declared as `number` instead of `doc` (decisions 0724, 0729) | Steer |
| Rule authoring | `rr-engine-version` | Missing `.engine` header on a policy file (`RR408`) or an outdated pre-0.3.0 `.engine` header (`RR407`) | Log |
| Rule authoring | `rr-cross-part-reads-a-base-relation` | A `cross_file` relation's rule reading a base relation directly instead of a per-file derived relation (decision 0727) | Steer |
| Rule authoring | `rr-document-columns` | Missing `doc` column, place column in `cross_file`, unstaged cross-file read from per-file rule, or multi-document per-file rule (decision 0729) | Steer |
| Rule authoring | `rr-input-outside-repository` | An `.input` directive reading an absolute path or a path climbing out of the repository | Steer |
| Rule authoring | `rr-join-by-part-of-a-name` | Joining into a relation through `split_dot`/`prefix`/`suffix`/`contains` without indexing by the part, or calling `split_dot` twice on one variable | Steer |
| Rule authoring | `rr-no-node-crosses-files` | A node, line, match, or token reaching a `cross_file` relation or a cross-file recursion (decision 0727) | Steer |
| Rule authoring | `rr-node-span-columns` | A relation column mixing nodes with spans (`RR201`), or placing a node or regex match directly into a `symbol` column without `text(...)` (`RR202`) | Steer |
| Rule authoring | `rr-recursion-carries-a-column` | A recursive relation carrying a redundantly mapped key (`RR105`) or an unread hop counter across a multi-relation cycle (`RR110`) | Steer |
| Rule authoring | `rr-strlen-of-a-text` | `text(n, t)` called only to measure `strlen(t)` instead of `@text_len(n)` | Steer |
| Rule authoring | `rr-substr-sql-numbering` | `@substr` called with SQL's 1-based start, `@length(h) + 1`, two arguments, or `@strlen(h)` prefix cuts instead of `cat(h, rest)` | Steer |
| Rule authoring | `rr-walk-costs` | A `within` walk joined on a name (`RR301`), an unseeded or catch-all `kind` recursion (`RR302`), or a rare-within-common subtree walk without `.shape` (`RR305`) | Log |
| Rule authoring | `rr-whole-file-regex` | A regex or substring scan over root `text(n, t)` (`RR105`), a capturing root regex (`RR106`), or `text(n, s)` materialized solely for a non-capturing `match` (`RR108`) | Steer |
| Rule authoring | `rr-loop-invariant-in-recursion` | A recursive rule repeating a loop-invariant `nearest`/`nearest_in_field`/`within` walk and filter every wave (`RR501`) | Log |
| Rule authoring | `rr-nearest-in-field` | `nearest` paired with `field`+`within` or `child`+`within` instead of `nearest_in_field` or four-argument `nearest` (`RR502`, `RR503`) | Log |
| Rule authoring | `rr-unscoped-ast-helper` | A broad AST text/regex helper unscoped to caller demand (`RR504`), or `nearest(t, a, ...)` with unbound `t` forcing `NearestFromAnc` (`RR505`) | Log |
| Rule authoring | `rr-no-inline-projection` | Shared projection helpers missing `no_inline` (`RR506`), wide multi-wildcard probes on staged/cross-file relations (`RR507`), or repeated `docof`/`doc` path joins (`RR508`) | Log |
| Rule authoring | `rr-quadratic-self-join` | Quadratic self-joins for argmin (`RR509`), universal negation (`RR510`), duplicate detection (`RR511`), and range-emptiness gap checks (`RR512`) | Log |
| Rule authoring | `rr-dynamic-regex` | Regex patterns built dynamically with `cat()` or `@concat()` from runtime variables (`RR513`) | Log |
| Rule authoring | `rr-kind-disjunction-explosion` | Multi-branch `kind()` or kind-name disjunctions multiplying surrounding joins instead of a small constant fact table (`RR514`) | Log |
| Rule authoring | `rr-stage-and-cross-hygiene` | Redundant `staged` (`RR515`), dual staged/unstaged reads (`RR516`), unused `doc` in `cross_file` (`RR517`), and wide padded tagged unions (`RR518`) | Log |
| Rule authoring | `rr-value-type-by-text` | `value(n, v), value_type(v, t)` instead of `value_type_of(n, t)` / `static_value_type_of(n, t)` (`RR520`) | Steer |
| Rule authoring | `rr-violation-template-and-guest-place` | Unescaped/unknown `{...}` placeholders in `.violation` messages (`RR521`), or reporting embedded `parsed()` guest nodes directly (`RR522`) | Steer |
| Rule authoring | `rr-aggregate-pitfalls` | `min`/`max` over `symbol` columns comparing opaque intern IDs (`RR523`), or two aggregates assigned to the same variable (`RR524`) | Steer |
| Native engine | `engine-device-addresses` | A GPU/device address stored into a struct field or written to memory instead of a block reference (decision 0740) | Steer |
| Native engine | `engine-block-copies-kept` | Block rows or projected nodes copied into host `Vec`s or maps instead of read in place | Log |
| Native engine | `engine-block-layout-fields` | A `Pod` struct in the block/delta crates carrying a `usize`, `isize`, pointer, or reference field | Steer |
| Native engine | `engine-host-computes-over-blocks` | Host-side loops reading `Runs`/`View` rows in `blocks`/`delta_*` instead of runner-placed operations | Log |
| Native engine | `engine-host-hashes` | Host-side `BlobId::of`, `Sha256::digest`, or `hash_bytes` calls in `blocks`/`delta_*` | Log |
| Native engine | `engine-host-never-sorts` | Host-side `.sort()`, `.sort_unstable()`, or `.sort_by_key()` in `delta_*` outside tests | Steer |
| Native engine | `engine-no-128bit-clif-vectors` | Hardcoded 128-bit Cranelift vector types (`I8X16`, `I32X4`, `I64X2`, etc.) in JIT code | Log |
| Native engine | `engine-no-128bit-simd-lanes` | Hardcoded 128-bit SIMD types (`Simd<u8, 16>`, `u8x16`, `u32x4`, `i64x2`, `uint8x16_t`, `__m128i`) | Steer |
| Native engine | `engine-no-device-readback` | `sync_host()` / `sync_host_range()` / `drop_copy()` device-to-host readback in `delta_*` | Steer |
| Native engine | `engine-no-git-processes` | `Command::new("git")` or `Command::new("/usr/bin/git")` spawned in engine Rust crates | Steer |
| Native engine | `engine-no-global-state` | Mutable `static`, `Atomic*`, `Once*`, `Mutex`, `RwLock`, or `thread_local!` in `delta_*` | Steer |
| Native engine | `engine-no-language-labels` | Hardcoded language string literals (`"python"`, `"rust"`, etc.) in `blocks` or `delta_*` | Steer |
| Native engine | `engine-no-machine-paths` | Hardcoded `/Users/<name>/` or `/home/<name>/` machine paths in `blocks` and `delta_*` (tests included) | Steer |
| Native engine | `engine-no-opt-out-marks` | `// copy: …`, `// copy (0353 step N)`, `// host point: …`, or `// zeroing: …` opt-out comments in `blocks`/`delta_*` | Steer |
| Native engine | `engine-no-raw-neon-or-arch-simd` | Raw `core::arch::aarch64`/`x86_64` SIMD intrinsics outside the dedicated SIMD crates | Steer |
| Native engine | `engine-no-zeroing-on-hand-out` | `write_bytes(..., 0, ...)`, `alloc_zeroed`, or `.fill(0)` on allocator hand-out paths | Steer |
| GPU kernels | `ukl-join-one-candidate-walk` | Duplicate candidate-walk loops or multi-site inlined candidate walks in `join_stages.uglykl` | Steer |
| GPU kernels | `ukl-sweep-one-walk` | More than one call site to `run_task` inside the `#ifdef SWEEP` build of `batch_runtime.uglykl` | Steer |
| Testing | `rerail-test-deterministic-waits` | Fixed wall-clock sleeps or multi-tick real-timer polling in unit tests | Steer |
| Testing | `rerail-test-no-wall-clock-ratio` | Wall-clock elapsed-time or timing-ratio assertions in tests | Steer |
| Testing | `rerail-test-use-stub-user-home` | Direct `HOME` or `USERPROFILE` env stubbing in tests instead of `stubUserHome` | Steer |
| Code hygiene | `rerail-no-todo-comments` | `TODO`, `FIXME`, `XXX`, `TO-DO` and `TO DO` deferred-work comments in TypeScript, JavaScript and Rust | Steer |
| Code hygiene | `rerail-test-no-duplicate-blocks` | Runs of 10 or more duplicated implementation lines within or across `src/` files | Log |
| Code hygiene | `rerail-test-no-hand-rolled-log-dedup` | Bespoke per-module, closure, static, or per-instance state built only to suppress repeated error logs instead of `nameOnce` or a plain log line | Log |

## Rule details

Each rule's details: what it flags and where, the history it is built on, and what it misses or may wrongly
flag. A Log rule's gaps say what is still on `main` today.

### `rerail-conformance-boundary`

Flags conformance code that starts a program with `child_process` instead of its command runner
(`conformance/process.ts`), imports from the pack-data, upstream or pack-generator scripts, holds a recorder, or writes
expected findings. It runs on TypeScript and JavaScript under `conformance/` and on anything under a `recorders/` folder
there; `conformance/process.ts`, the check's worker pool `conformance/languages/shards.ts` (it forks its own worker
script, not a program) and generated files are out of scope. Type-only `child_process` imports and JSON or YAML
data under a pack's `upstream/` pass; type imports from the authoring path are caught.

History: Built on #85's three direct `git` calls and #177's runner bypasses and nine authoring-path imports; it caught the
first draft of each and the unmerged direct calls of #160 and #175, fell to 0 at #177's merge, and the only rises in 15
recent merged PRs were #155's and #141's recorders, added before #177 moved recorders out of `conformance/`.

Gaps: The `samplesTree` route to `aws` through `scripts/s3/pack-fixtures.mjs` bypasses the runner and is not seen.
`scripts/pack-data/` still calls `child_process` directly and is out of scope.

### `rerail-conformance-pinned-data`

Flags network calls (`fetch`, `x.fetch`, Node's `http`/`https`, `undici`) and programs that download or install (`aws`,
`curl`, `git clone`, `git ls-remote`, `git remote add`, `npm ci`, `uv sync`) in conformance code, which reads only pinned data
through `scripts/s3/pack-fixtures.mjs`; network work belongs in `scripts/upstream/` or `scripts/pack-data/`. It runs on
TypeScript and JavaScript under `conformance/`, leaving out `conformance/process.ts` and generated files.

History: Built on #85's corpus download, #125's release fetch, #179's release polling and bump, and #177's `aws s3 cp`;
it caught the first draft of each, was 0 at #177's merge and quiet on 15 recent merged PRs.

Gaps: Log until it has run a while; its history shows no false positive, and main has 0 matches today. The `git fetch` of a pinned
base commit in `ungated.ts` is allowed and not matched, and the indirect `aws` route through the fixtures transport is
not seen.

### `rerail-host-sdk-imports`

Flags imports of coding-agent SDKs (`@anthropic-ai/claude-…`, `@openai/codex…`, `@cursor/sdk`, `@mariozechner/pi-…`, the
OMP SDK) and of Pi's tool schema library `@sinclair/typebox` outside `src/hosts/`, in every import form: `import`,
`import()`, `require`, `createRequire(…)(…)`, `import x = require()`, `/// <reference types>` and `declare module`. It runs
on TypeScript and JavaScript under `src/`, leaving out `src/hosts/**` and tests; shared layers describe the host surface
they need with their own types.

History: Built on #1's footer draft and #26, which moved the hosts into `src/hosts/` but left the OMP and Pi register
functions in `src/harness/native-semantic-tools.ts`; it caught both, was quiet on #19's `PresentationContext` fix
(14 → 13) and on 16 recent merged PRs.

Gaps: Log until `registerOmpSemanticTools` and `registerPiSemanticTools` move into `src/hosts/omp` and `src/hosts/pi`;
3 matches on main today, all in `src/harness/native-semantic-tools.ts`. It does not check that one host's SDK stays in
that host's folder.

### `rerail-language-branching`

Flags code that branches on a language, family or embedding (`Family::of(…) == …`, `GrammarDialect::Blade`, `Via::…`,
`matches!` and `match` arms on language labels, TypeScript `language === "python"` and `.includes(language)`) outside
its Engine Adapter, the embedders, the registry or the family's own modules; elsewhere the code asks the adapter
(`with_adapter!`, `with_embedder!`) or reads the registry. It runs on `native/src/**/*.rs` and `src/**/*.ts`, leaving out
`language.rs`, `language/**`, `build_languages.rs`, family-named modules, tests and `#[cfg(test)]` items.

History: Built on #32's Blade branches and #132's first draft, where PHP's scope module branched on Blade's view
embedding; it caught both and five unmerged branch commits, dropped 259 → 22 → 2 across #33's and #44's moves into the
adapter, and was quiet on #52's merge and 17 recent merged PRs.

Gaps: Log until the 4 branches on main today move onto the family's adapter: the Forte choices in `tape.rs:1170` and
`workspace/evaluate.rs:856`, the Blade guard in `encode_blade` (`tape.rs:1278`), and `import_target.rs:89` refusing
`importTarget` by family. Misses `use Family::*` with bare variants, `as` aliases, label constants, `.eq("python")`,
`grammar.name() == "blade"`, `if let "python" = language`, TypeScript `{…}[language]` lookups and template literals;
`scripts/` is out of scope. A new family module with a neutral name is flagged until the exemption names it. Grammar
node kinds (`node.kind() == "block"`) are branching too (#373 review) but are flagged by
[`rerail-grammar-node-kinds`](#rerail-grammar-node-kinds), in Log, not here.

### `rerail-command-sigil`

Flags code that decides the command sigil itself (a Codex test choosing `$` over `/`, a local `sigilFor`, a Codex table)
and text a Codex user can read that hard-codes a slash before a Rerail command (`/rerail-start`). The sigil comes from
`commandSigil` on `ADAPTER_CAPABILITIES` in `src/engine/adapter-contract.ts`, passing the host or agents in where missing.
It runs on `src/**/*.ts`, leaving out the OMP, Pi, Claude Code and Cursor hosts, OMP- and Pi-only text, `show-me.ts`,
the adapter contract and tests.

History: Built on the hard-coded slashes of #1, #23, #25, #121 and #182 (including `renderNotNow`) and the local sigil
decisions of #19, #61 and #222; it caught every one and was quiet on 16 recent merged PRs.

Gaps: Misses a bare-slash `"/" + command.name` or `` `/${command.name}` `` (legitimate for Claude Code and Cursor), a
hard-coded `$rerail-start` (legitimate in Codex-only notes) and a slash right after a substitution. Text that names a
slash command as a family noun ("Adds /rerail commands") is flagged.

### `rerail-fixed-value-lists`

Flags a restated whole list of hosts, audit scopes, statuses, modes or failure codes, rule modes or pack categories, as a
union type, array, `z.enum` or `switch`, where it should derive from the shared constant: `RERAIL_HOSTS`
(`src/engine/adapter-contract.ts`), `AUDIT_SCOPES`, `AUDIT_STATUSES`, `AUDIT_MODES`, `AUDIT_FAILURE_CODES`
(`src/engine/audit/audit.ts`), `RULE_MODES` (`src/engine/catalog/rule-mode.ts`) and `RULE_PACK_CATEGORIES`
(`src/engine/catalog/rule-packs.ts`). It runs on TypeScript under `src/`, `scripts/` and `integration/`, leaving out the
owners, the storage schema and migrations, tests and generated files; subsets and supersets pass.

History: Built on #1's copied failure-code lists, which #45 consolidated, and #162's rule-mode copy; it caught both, was
quiet on #45's merge (16 → 14) and on 14 recent merged PRs.

Gaps: Log because `AUDIT_STATUSES`, `AUDIT_FAILURE_CODES`, `RULE_PACK_CATEGORIES`, `AUDIT_SCOPES` and `AUDIT_MODES` are not
exported from `src/engine/index.ts`, so `scripts/` and `integration/` cannot follow the message; 15 matches on main today.
Misses reordered lists; matches inside comments and strings. UI host maps and Rust mode lists are out of scope.

### `rerail-git-no-lazy-fetch`

Flags a Git spawn whose environment does not turn lazy fetch off (`GIT_NO_LAZY_FETCH`), any Git started outside the
engine's Git module, `src/engine/git.ts` (`runGit`), including bare `"git"`, a hand-built Git path and shell command
strings, and a `git diff` or `git status` argument list without `"--no-renames"`: with lazy fetch off, rename
detection fails in a partial clone that lacks the source's blob. An argument list is an array opening with `"diff"` or
`"status"`, after any leading options, that is passed straight to a Git helper (`runGit`, `gitText`, `gitReadAsync`, a
local `git` or `gitPaths` wrapper) or that holds only strings, one of them an option (`const STATUS_ARGS = ["status",
"-z"]`). It runs on `src/**/*.ts`, leaving out tests and declaration files.

History: Built on #152's first draft, whose `readGitBlobs` spawned `cat-file --batch` without the variable, and on #1's
four Git spawns outside any owner that #23 gathered; it caught #152's draft (3 → 4) and was quiet on its fix, its merge
and 20 recent merged PRs. The rename clause came from #373's review: `headless-scan.ts`'s `git diff` failed in a sparse
partial clone on an edited rename, and #373 fixed it (1 → 0). The clause first read any array opening with `diff` or
`status`, so it flagged a `[filter, column]` table (`["status", audits.status]`) on #704 and two command-name lists on
`main` (`["status", "remove"].includes(…)`, merge assist's `ACTIONS`); it now reads only argument lists (2 → 0), and
still catches every Git `diff` and `status` list on `main` with its `"--no-renames"` taken out.

Gaps: Misses a local function returning a Git path, an aliased `gitExecutable` import, `Bun.spawnSync(["git", …])`, an
execa tagged template, and an env passed as a value. Rust's `Command::new("git")` is not covered. The rename clause
reads only array literals that start with `diff` or `status`: an argument list built another way, `git log` or
`git show` with `--name-status`, `--stat` or `--follow`, and `-c diff.renames=false` instead of the flag are not seen.
Nor are a list that holds a variable and is kept in a constant before the call, one passed to a helper whose name has
no `git` or `Git` in it, one passed to `spawn` inside `src/engine/git.ts`, and an all-string list with no option
(`["diff", "HEAD"]`).

### `rerail-home-file-names`

Flags a hand-kept list of the Rerail home's file names (an array, `Set`, regex, `switch` or object keys spelling
`daemon.json`, `consent.json`, `rerail.sqlite` and the rest) where it should be built from the file-name constants their
writers export, such as `RERAIL_DATABASE_FILE` and `DAEMON_STATE_FILE`, keeping suffix patterns like `-wal`. It runs on
`src/**/*.ts`, leaving out tests and generated files; prose naming files passes.

History: Built on #222's uninstall list; it caught the first draft sent back in review, and the fix and merge still
matched because they kept a hand list, which drifted when #241 added `access-token`. It is not quiet on recent merged
work: #362 merged two more hand lists, the private files in `src/engine/storage/private-files.ts` and the agent's
denied Read patterns in `src/setup/harness-registration.ts`. This pull request builds uninstall's list and the
harness-registration one from the writers' constants.

Gaps: Log because 1 match is on main today, `PRIVATE_HOME_FILES` in `src/engine/storage/private-files.ts`: the
engine cannot import the daemon's and the coding-agent store's constants (`DAEMON_STATE_FILE`, `DAEMON_LOG_FILE`,
`DAEMON_ACCESS_TOKEN_FILE` in `src/runtime/`, `CLAUDE_STATUS_DATABASE_FILE` in `src/setup/`) until they move into
`src/engine/storage/`. Misses `Set.add` chains, names built by `.map`, regexes like `/daemon[.](?:json|log)/` and lists
of only generic names (`current`, `versions`, `bin`, `packs`). An owner's own side-file list is flagged.

### `rerail-home-file-paths`

Flags `join` or `resolve` of the Rerail home with `current`, `versions`, `update-state.json` or `bin`, and the same paths
built as templates, where the active-version link, versions folder, update record and launcher paths should come from
the updater. It runs on `src/**/*.ts`, leaving out `updater.ts`, tests and generated files; the first argument must be a
home.

History: Built on the paths re-spelled by #25, #140 and #222; it caught each at the commit that added it, dropped at
#133, the one fix, and was quiet on 17 recent merged PRs.

Gaps: Log until the four names are exported constants in a module `src/engine/` can import and the matcher stops matching
comments; 11 matches on main today. `join(context.home, "bin")` with the user's home is logged; `home + sep + "current"`
is missed. `scripts/` is out of scope.

### `rerail-no-code-execution`

Flags code that runs a rule pack's match or a repository's config instead of reading it as data (`child_process`,
`node:vm`, `eval`, `new Function`, computed `import()` or `require`), and npm installs, uninstalls and updates without
`--ignore-scripts`. It runs on `src/**/*.ts`: the code-running checks in `src/engine/catalog/`, the pack store, pack and
repository set-up and repository start; the npm checks everywhere but `src/setup/updater.ts`; tests and fixtures are out.
`npm rebuild` passes.

History: Built on #140's first draft, which ran pack match checks in a child Node process and uninstalled packs without
`--ignore-scripts`; it caught it (0 → 5) and was quiet on its fix, its merge and 14 recent merged PRs.

Gaps: Log until it has run a while; main has 0 matches today. Rerail's own core install in the updater runs without `--ignore-scripts` and is
out of scope.

### `rerail-no-message-classification`

Flags TypeScript and Rust that classify a failure by another Rerail component's message wording (`startsWith`,
`includes`, `.test`, `===`, `switch`, `contains`, `match` on a message or a local constant holding the wording), and code
that parses steer notices back out of their text instead of building them from structured rule data. Classify by the
failure's code or a shared constant. It runs on `src/**/*.ts` and `native/src/**/*.rs`, leaving out tests, generated
files and the npm adapters `src/runtime/npm.ts` and `src/setup/rule-pack-store.ts`.

History: Built on the steer parsers of #19 and #61, #46's four message recognisers, #45's blind-file check and #162's
late-steer lead; it caught each first break, #162's fix cleared the steer-parse matches, and it was quiet on 18 recent
merged PRs.

Gaps: Log because a person's or another program's text in a variable named `message` or `error` (git stderr, SQLite's
"database is locked") cannot be told apart; 14 matches on main today. Misses renamed variables, an HTTP body read as
text, `Set` membership, `.some(m => msg.includes(m))` and a literal duplicated across files; `conformance/` and `ui/`
are out of scope.

### `rerail-pack-package-names`

Flags code that spells out the rule pack package prefix (`@neralabs/rerail-pack-`, `rerail-pack-` and template literal
types built on it) to build or parse a pack's npm package name or install folder. It runs on `src/**/*.ts`, leaving out
the owner `src/engine/catalog/rule-packs.ts`, generated files and tests. Build Rerail's own names with
`rulePackPackageName` from that module; recognise a name and its id with `packIdOfPackage` or
`RULE_PACK_PACKAGE_NAME` beside it.

History: Built on #140, which added 8 restatements of the prefix (0 before it, 4 already on its branch); #340 took it
from 8 to 1, it stayed quiet on 15 recent merged PRs, and #373 fixed the last, the folder join in `rule-pack-store.ts`.

Gaps: A substitution that reads like words (`${id as string}`) is let through, and `rulePackPackageName` builds only
`@neralabs` names, so it is wrong for a third party's pack.

### `rerail-session-paths`

Flags code that reads `RERAIL_STORAGE_ROOT` or `RERAIL_MODEL_PATH` from the environment, rebuilds the default storage root
or the bundled model path (for example from `import.meta.url`), or guesses the default root from a folder name. It runs
on `src/**/*.ts`, leaving out tests, `src/engine/package-root.ts` and the owner `src/runtime/session-paths.ts`. Resolve
paths once with `resolveSessionPaths()`, `resolveModelPath()` and `isDefaultStorageRoot()` and pass them in; for another
checkout's default root, as scrub and the support bundle need, call `defaultStorageRoot(checkout)`.

History: Built on #19's own model path in the rule-draft code and #1's daemon copy, both dropped by the #26 fix, and on the
folder-name guess #221 merged. It is not quiet on recent merged work: #368's scrub and #377's support bundle each built
another checkout's `.rerail/sessions` by hand; this pull request routes both through `defaultStorageRoot`.

Gaps: Misses `process.env[CONSTANT]` and a default built in two `join` steps. May flag the variable passed through into
a child's environment (`RERAIL_STORAGE_ROOT: env.RERAIL_STORAGE_ROOT ?? x`) and a folder-name check on another path, such
as `basename(dirname(identityPath)) === ".rerail"`, which the message says to keep. A bare `bundledModelPath()` that skips
`RERAIL_MODEL_PATH` is not flagged, because #26 merged that shape as the fix.

### `rerail-start-state`

Flags code that turns a checkout's status into a start state (`if (!status.started) return "stopped"`), tests started
and set-up together, or decides from a start state whether Rerail runs (`["started", "not-set-up"].includes(…)`). It
runs on `src/**/*.ts`, leaving out the owner `src/runtime/repository-start.ts`, `src/engine/**`, `src/activation/**`,
tests and generated files. Use `stateOf` and the owner's decisions in `src/runtime/repository-start.ts`.

History: Built on the copies #23, #25 and #26 merged (a private `stateOf` copy, a host extension that had to change in
lockstep when `not-set-up` was added) and their first drafts; quiet on 16 recent merged PRs, and no fix exists to check.

Gaps: Log because the owner has no "runs here" predicate yet and engine code cannot import it; 7 matches are on main
today, one from #413's headless scan. Misses `status.started === false`, `=== true && … === true`, a `Record<RepositoryStartState, boolean>` table,
`answered === "stopped"` used as a decision, and the older `=== "started"` spelling of "runs here". Its patterns also
match in comments and strings, such as a two-element `z.enum(["started", "not-set-up"])`.

### `rerail-table-probes-in-storage`

Flags a query of `sqlite_master` or `sqlite_schema` that checks whether a table or column exists, and code that catches
a `no such table` error instead of asking first. It runs on `src/**/*.ts`, leaving out `src/engine/storage/**`,
`claude-status-store.ts`, tests and generated files. Put the probe in the storage layer, beside `missingSchemaObjects` in
`src/engine/storage/database.ts`, and call it from there.

History: Built on the probes in the first drafts of #25 and #45 and the one re-added in #21 after #23 deleted it and
caused `no such table: checkouts`; quiet on the #49 central fix and on 12 recent merged PRs.

Gaps: Log because storage exports no table check to call yet and maintainers merged and kept all three probes, two at a
review's request; 6 matches are on main today, in `audit-store.ts`, `setup-review.ts`, `repository-start.ts`,
`settings-entries-store.ts`, `scrub-cli.ts` and #413's `headless-scan.ts`. The probe in
`src/runtime/repository-start.ts` is needed (it covers a file whose creator has not committed the schema), so it must
move, not go; the message says so.

### `rerail-walk-limits`

Flags TypeScript that restates a repository walk's skipped folders (a list of `node_modules`, `.git`, `target` and the
like) or its file and byte limits. It runs on `src/**/*.ts` and `src/**/*.tsx`, leaving out the owner
`src/engine/code-rule/code-rule-enforcer.ts`, tests and generated files. Import `IGNORED_DIRECTORIES`, `AUDIT_MAX_FILES`,
`MAX_SOURCE_BYTES` and `AUDIT_MAX_SOURCE_BYTES` from that module; budgets for other inputs may differ.

History: Built on the walk copy that reached main in #1 and the first draft of #19's bound copies, both now replaced; quiet
on #26's moves and on 20 recent merged PRs from #140 to #354.

Gaps: Misses glob lists (`"**/node_modules/**"`), object-key sets, inline checks like `files.length >= 100_000` and
single-name sets used with `startsWith(".")`. May flag dependency checks and classifiers that name two of the folders
(`part === "node_modules" || part === "vendor"`), a regex literal naming them, names in strings, and other caches or
budgets with the same number; the message says to leave names not about walking a user's repository.

### `rerail-fixtures-root`

Flags Rust in `native/` that reaches the fixtures directory by a relative path (`../fixtures/…`, in `include_str!` and
the like) or through the oracles variable. It runs on `native/**/*.rs`, leaving out `native/build.rs`,
`native/crates/lang/src/code_rule_dsl/fixtures.rs` (where the two macros read the variable) and `native/target/**`. Use the
`fixtures_dir!` and `oracle!` macros, which follow the fixtures directory override.

History: Built on #56 and the later breaks it caught in their first drafts (an async oracle, two pre-convention imports
and others); quiet on their fixes and on 16 recent merged PRs; #56's 18 relative lines stayed on main until they
were moved to `oracle!()`. Revision 2 left out `fixtures.rs` instead of `mod.rs` once the macros moved there: revision 1
flagged the macros' own reads of the variable, the one place the rule sends every other file to.

Gaps: Misses paths built in pieces (`push("..")`, `push("fixtures")`, or a root split across statements). May flag an
ordinary Rust string used as test input that happens to contain `../fixtures/`.

### `rerail-generator-placement`

Flags a script that writes files (Node `fs` write calls, Python `open(…, "w")` and `write_text`, shell redirects and the
like) when it sits in `packs/` or `native/src/` beside its output. It runs on scripts in those trees, leaving out
`packs/*/upstream/**`, fixtures and tests. Put generators that write committed files under `scripts/generate/`, as the
pack builders in `scripts/generate/packs/` are.

History: Built on the first draft of #41 and the engine generators #1 put in `native/src`; quiet on #41's merge, on #26's
move and on 15 recent merged PRs.

Gaps: Misses an aliased destructure (`const { writeFile: w } = fsp`), `fh.write` after `open(…, 'w')`, a computed
`fs['writeFileSync']`, a variable Python mode, `os.replace`, `SplFileObject`, `sed -i` and a relative redirect after
`cd`; the shell clause reports only a file's first write, and the `scripts/dsl` generators are out of scope. May flag a
script that writes only into a `mkdtemp` directory; the message says to leave temporary output.

### `rerail-pack-rule-test-placement`

Flags a test of one or a few code rules of a single pack that sits anywhere under `test/engine/` other than
`test/engine/code-rule/pack-rules/`. It runs on `test/engine/**/*.test.ts`, leaving out the pack-rules folder itself, the
node pack module-system tests and `test/engine/catalog/javascript-rule-options.test.ts`, which is not a pack-rule test.
Engine-feature, pack-wide and conversation-rule tests stay where they are.

History: Built on every flat pack-rule test from #43 to #73, #64, #106's duplicates and #67, and their branches, each fix
back to its base or below; quiet on 15 of 16 recent merged PRs, rising only on #177's JavaScript rule options test, now
excluded.

Gaps: None known.

### `rerail-rule-documents-in-packs`

Flags a rule draft anywhere, and a code or conversation rule document outside a pack's `rules/` or `candidates/` folder.
It runs on every `*.json`, leaving out `packs/*/rules/`, `packs/*/candidates/**/rules/`,
`docs/rule-syntax/packs/*/originals/`, `docs/rule-syntax/packs/*/source/**`, `fixtures/packs/**`, `node_modules`,
`target`, `*.expected.json` and `native/grammars/**`. Code and conversation rule documents under `fixtures/` pass as
engine test inputs unless a folder on their path is named `rules`, `candidates`, `probes` or `policies`; rule drafts
under `fixtures/` are still reported.

History: Built on the first drafts of #176 (`packs/*.draft.json` and its three-way split) and #183 (a rule draft in a host
fixture); quiet on both fixes and on 15 recent merged PRs.

Gaps: A draft inside `fixtures/packs/**` or a pack's `rules/` folder is left to pack validation. May flag a recorded API
response shaped like a rule; the message says it may stay. Moving a conversation rule into `candidates/rules/` needs
pack validation's conversation-rule support.

### `rerail-pack-data-helper-copies`

Flags an upstream generator that defines its own copy of a shared pack-data helper (`ECMA_EXTENSIONS`,
`codePointColumn`, `splitLines` and the like), or that fakes the working directory itself (`process.chdir`, assigning
`process.cwd`, `defineProperty`). It runs on `.mjs`, `.js`, `.cjs` and `.ts` under `packs/*/upstream/`, leaving out
`packs/complexity/**`, tests, fixtures, publish output and samples. Import the helpers and the working-directory fake from
`scripts/pack-data/eslint-expected.mjs`.

History: Built on #31, which added the copies (3 to 8), and a working-directory pin that went 8 to 10 and back on its fix.

Gaps: Log because `ECMA_EXTENSIONS` and `splitLines` have no shared owner yet, so the unowned clause can only ask for the
copies to change together; 8 matches are on main today, in 4 JavaScript and TypeScript generators.

### `rerail-pack-data-runtime-names`

Flags a pack-data recipe that writes or composes a versioned tool runtime name (`lizard-${version}`,
`typescript-eslint-8.70.1`, a `runtimes/` path, concatenation or a prerelease suffix). It runs on `scripts/pack-data/recipes/**/*.ts`,
leaving out tests and fixtures. Take the runtime from the upstream runtime its gates manifest names (`upstream.runtime`),
so a version bump reaches it.

History: Built on the first draft of #179 (two breaks) and #338's head, which built a new name the day after #234 fixed
one; it drops on #234's fix and stays quiet on #177, the only other merged PR touching recipes. #373 fixed the last
two, in `python.ts` and `complexity.ts`.

Gaps: Not flagged by design: `rust.ts` installs its toolchain from `common.TOOLCHAIN`, not from the clippy runtime in the
gates manifest.

### `rerail-pack-data-through-publish`

A conversation rule on shell tool calls. It fires on a workstation upload of pack data to S3: `fixtures:push` through
`npm`, `pnpm`, `yarn` or `bun`; `pack-fixtures.mjs` with `push`, `upload` or `samples push`; `aws s3 cp`, `mv` or
`sync` into `s3://nera-test-fixtures/rerail/` or the bucket root; and `aws s3api` `put-object`, `copy-object` or a
multipart upload with `--bucket nera-test-fixtures --key rerail/…`. It reads through chains, `bash -c`, `env`, `sudo`,
`timeout`, `xargs`, `aws-vault exec`, `op run` and `VAR=` prefixes. It lets through a single `--dry-run` command (npm
needs `--` before it), `fixtures:pull`, `fixtures:stage`, `pack`, `samples` without `push`, downloads, `s3 ls`,
`put-object-tagging`, other bucket prefixes, `gh workflow run pack-data-publish.yml`, and commands that only write
text: `git commit`, `gh pr|issue|release create|edit|comment`, heredocs and a leading `rg`, `grep`, `sed` or `awk`.
Data goes through `fixtures:stage` into `publish/`, is committed, and a maintainer dispatches pack-data-publish.

History: Built on the direct pushes in #207, three rounds of #208 and #338; every one is caught as the command that made
it, the fixes and the bot publishes pass, and on 297 real session commands it fires only on the 7 real workstation
uploads.

Gaps: A real push chained after a `git commit` or heredoc in the same command is missed, as are
`samples --pack react push` and `npm exec -- node …pack-fixtures.mjs push`; a dry-run flag inside a shell comment
exempts the push. A push inside a quoted `echo` after a separator may fire. A command passed as an argv array is not
read. A maintainer's sanctioned S3 repair is steered too.

### `rerail-provenance-writers`

Flags writes of `provenance.json` or `LICENSES.md` outside the shared writer, writes of a project's
`licenses/<project>/UPSTREAM.md`, a second parser or list of its `Not copied` lines, and a hand-kept copyleft list.
Per-file provenance goes through `writeProvenance` in `scripts/pack-data/provenance.mjs` (Python: `write_provenance`),
`Not copied` paths are read with `readUpstreamSources` in `scripts/s3/pack-fixtures.mjs`, and copyleft samples live in
`scripts/samples/licences.ts`. It runs on `scripts/**`, `conformance/**` and `packs/*/upstream/**` (TypeScript,
JavaScript and Python); tests, fixtures, `publish/`, the owners, `scripts/upstream/bump.ts` and
`scripts/check/check-licenses.mjs` are out of scope. Reading a record, or writing a tool's own
`upstream/<tool>/UPSTREAM.md`, passes.

History: caught Ruff's own `Not copied` parser and the six stale licence-record writers that reached main after #177
(all gone at #234's merge), the node generator's own provenance writes on #207 and the hard-coded Ruff copyleft list on
#85; quiet on 16 recent merged PRs.

Gaps: Misses a path held in a variable declared in another function, Python `record = LICENSES / "UPSTREAM.md"` then
`record.write_text(…)`, a copyleft list under an unrelated name and `UPSTREAM.md` as a template literal. A new script
that moves the Source row with the pins, as `bump.ts` does, is steered. Sample-licence trust and a second licence
decider are not covered: no code shape tells the break from the fix.

### `rerail-workflow-script-facts`

Flags workflow facts kept by hand instead of read from their owners: built hook entry paths (read `ENTRY_POINTS` from
`dist/engine/package-root.js`), `paths-ignore` and `src`+`native` trigger lists that restate what core ships (use
`coreChanges` from `scripts/release/core-paths.mjs`), hand-listed tool-pack matrices, and tests on a pack or tool name
such as `matrix.pack == 'php'` where the pack's own data says what it needs. It runs on `.github/workflows/` and
`.github/actions/` YAML. `dist/cli/cli.js` and `dist/index.js`, a workflow's own inputs and the `'all'` placeholder
pass.

History: caught #1's hook paths (fixed by #51), the first draft of #85's hand-listed legs, #204's `paths-ignore` (fixed
by #211) and the PHP and Clippy name tests of #155 and #141; quiet on #51, #211, #177 and 16 of 18 recent merged PRs,
while #85's merge keeps its test-pinned nightly and recorder lists.

Gaps: Log until `upstream-bump.yml:161` stops testing `matrix.pack == 'php' || matrix.pack == 'blade'` (2 matches on
main today): no planning step emits the runtime a leg needs yet. Misses a trigger list by file type (`**/*.ts`,
`**/*.rs`); in a `src`+`native` list only the second core entry is reported; `inputs.pack == 'complexity'` on a rule
pack gets the generic advice. The repo pass skips hidden `.github/`, so these counts come from a copy of the tree;
live checks are unaffected.

### `rerail-workflow-shared-conditions`

Flags the second and later `github.head_ref != 'changeset-release/main'` release pull request skips in one workflow
file. Decide the skip once, as an output of a job the others need (`ci.yml`'s changes job), and read that output in
each job. It runs on `.github/workflows/` and `.github/actions/` YAML.

History: recorded #81's repeated skip across four jobs and its growth in #179; quiet on every other recent merged PR.

Gaps: Log until `ci.yml` decides the skip once; main has 6 matches today (`ci.yml`'s 2nd–7th skips), counted on a
copy of the tree because the repo pass skips hidden `.github/`. Misses a skip spelled
`github.event.pull_request.head.ref == 'changeset-release/main'` inside a `!( … )` group, and other repeated guards
(fork and Dependabot trust, `repository_owner`).

### `rerail-ui-api-precedence`

Flags dashboard code that ranks rule-setting owners, compares folder depth or puts rule before pack, and code that
builds a decider object (`{ by, folder, target }`) instead of showing the `…Source` deciders the rules API returns. It
runs on `ui/**/*.js`. Rendering a decider as text and copying `*Source` fields pass; the engine's precedence lives in
`src/engine/catalog/rule-configuration.ts`.

History: caught the first draft of #50 and each self-review round's new copy; #50's merge keeps the two constructs the
maintainers merged and kept, and #196's deletion of one drops a match; quiet on 14 other merged PRs that touched `ui/`.

Gaps: Log because the API cannot yet say which folders a setting would decide and the settings write returns no
deciders, so the only compliant change today would delete the optimistic update. Main has no matches since #1007
removed the pack sheet's suppression-comments switch, and with it `packSettingDecides` (`ui/derive.js`) and the
client-built `decider` (`ui/settings-writes.js`), the 10 matches it had before. An `if` that renders
text from `source.by` is flagged. Misses ranking under names it doesn't know and an optimistic update that drops the
decider.

### `rerail-ui-color-tokens`

Flags raw colours in the dashboard: hex values, colour functions, named colours, hex inside `data:` URIs, effect
tokens that are not black or white alphas, and redefinition of a Nera token. Use a Nera token from
`ui/tokens.generated.css` or a `base.css` page-local token built from them. It runs on `ui/**` CSS, JS, MJS and HTML;
`ui/tokens.generated.css` is out of scope, and the six named effects in `base.css` (`--lift`, `--scrim`, the shadows)
pass as black or white alphas.

History: caught #196's raw token commits and #209's override; quiet on #353's fix, #209's fix and 15 recent merged PRs
that touch `ui/`.

Gaps: Flags ids, fragments and private fields such as `#add` or `this.#fade`, an effect whose value continues on the
next line, `#000` in `mask-image`, `[fill="white"]` selectors and a quoted colour in a comment. Misses `COLOR:white`,
`style['background-color']`, named colours on continuation lines, and system colours such as `Canvas`; a raw `#` in a
`data:` URI gets the generic message.

### `rerail-ui-pure-modules`

Flags imports of I/O or DOM modules (`api.js`, `poll.js`, `shell.js`, `dom.js`, `app.js`, the writes modules,
`views/`, `render/`, `frame/`) and use of `fetch`, storage, `document`, `window`, `location` or `history` in the
dashboard's pure modules. Do that work in `poll.js`, a writes module or a view and pass the result in. It runs only on
the seven files `ui/README.md` lists as pure: `derive.js`, `first-open.js`, `pack-model.js`, `history-model.js`,
`sessions-model.js`, `settings-model.js` and `repo-rules.js`. Imports of `state.js`, `format.js`, `routes.js` and
`render/rule-sheet-model.js`, and shadowed names such as a local `document`, pass.

History: caught the first draft of `ui/repo-rules.js` in #196; that import was merged and kept; quiet on 13 other merged
dashboard PRs. There is no fix to gate on.

Gaps: Log because main has 2 matches today, `ui/repo-rules.js` importing `api.js` and `poll.js`, which the maintainers
kept; the file must be split or dropped from the pure list first. Flags `export default "./api.js"` and treats a
destructured `({ fetch }) =>` or `catch (fetch)` as the global. Misses bracket access such as `window["fetch"]`. The
scope is a hand copy of the README's list.

### `rerail-grammar-node-kinds`

Flags tree-sitter node kinds named in shared native engine code: a kind compared with `node.kind()` (`==`, `!=`), listed
in a `match` on a kind or in `matches!`, tested with `.ends_with("comment")` or `["…"].contains(&node.kind())`, or passed
to `kind_id`, `kind_ids` or `id_for_node_kind`. Kinds are per-grammar names, so shared code that names one branches on a
language (#373 review). Put them on the family's Engine Adapter (`Adapter::COMMENT_KINDS`, `PREAMBLE_KINDS` and
`BODY_KINDS`, from #400; `ScopeRules::REFERENCE_KINDS` and `NAME_KINDS`; `ValueRules::EXPRESSION_KINDS` and
`VALUE_KINDS`) and read them through `with_adapter!(Family::of(dialect), A => …)`. Code that only runs once its family is
chosen moves into the family's module or is named for the family.

It runs on `native/src/**/*.rs`. Left out:
- the adapter, `language/adapter.rs` and `language/adapter/**`;
- family-named modules: a folder or file named for a registry family, language or dialect (`python`, `ecma`, `php`,
  `blade`, `vue`, `rust`, `sql`, `javascript`, `typescript`, `tsx`), alone or joined to another word with `_`, and
  `phpdoc`. A rule cannot read `languages/*.json`, so the names are kept by hand;
- modules not named for a family that only run after it is chosen: `calls/summary.rs`, `value/structure.rs` and
  `literal/annotation.rs`, `offsets.rs` and `semantic.rs` (Python); `value/key.rs`, `module_graph.rs` and
  `import_target/` (Ecma); the linters' suppression readers in `suppress/`, each read by its family's `suppresses`;
  the literal grammars (`brace`, `percent`, `printf`, `scanf`, `eslint_directive`) and their `formatArgs` styles, whose
  kinds are Rerail's own;
- in `language.rs`, `matcher/arguments.rs`, `matcher/format_args.rs`, `matcher/resolve.rs` and `scope/usage.rs`, the
  functions that run only after dispatch, listed by name in one clause per file, and `matcher/arguments.rs`'s check
  behind the `estree` flag, which only Ecma accepts;
- functions named for a family (`fn prepare_python`, `fn php_holds`), and `match` arms on a family-named variant
  (`LiteralHost::PythonString`, `OwnKinds::Blade`);
- tests and `#[cfg(test)]` items.

Punctuation tokens (`","`, `"("`) and `ERROR` pass: tree-sitter names them the same in every grammar. The triage of
every match is in [HISTORY.md](HISTORY.md#rerail-grammar-node-kinds-grammar-node-kinds-only-on-the-familys-adapter).

History: Built on #50's `rerail-ignore` reader, whose comment, preamble and Python body kinds review flagged on #50 and
which merged unchanged; the #373 review answered that they are branching, and #400 moved them onto each family's
adapter. The rule matched those 3 lines before #400 and matches none of them since.

Gaps: Log until the 11 shared matches on main today move onto the adapter: `compile/resolve.rs`'s `parenthesized_expression`, `dotted_name`,
`attribute`, `scoped_identifier` and `this` (6), `matcher/arguments.rs`'s `named_children` and `unparenthesized`,
`matcher/compare.rs`'s `element_index` and `unparenthesized`, and `matcher/util.rs`'s `is_comment_kind`, each reached
for several families. Misses kinds held in a constant or variable before the comparison, field names
(`node.field("name")`), helpers taking one kind (`has_token(&node, "type")`) and a kind read under another name than
`kind`. A new after-dispatch function in one of the five listed files, or a new family module with a neutral name, is
flagged until it is listed.

### `rerail-language-facts-from-registry`

Flags hand-kept lists of file suffixes or language names in shared engine and host code: Rust arrays, or-patterns,
`matches!`/`vec!` and chains of `ends_with(".py")` holding two or more, match arms mapping a suffix to a language, and
TypeScript arrays, unions or objects in `src/engine/code-rule/`. Take them from the registry (`label_of_path`, the tables
`language.rs` includes; host `CODE_RULE_DIALECT_SUFFIXES`, `SOURCE_LANGUAGES`, `LANGUAGE_REGISTRY`). It runs on
`native/src/**/*.rs` and `src/**/*.ts`; the registry's `language/` folder, `build_languages.rs`, generated files,
tests, `#[cfg(test)]` items and a family's own modules (named for the family) are left out, as are linter-port and
resolver probe-order files.

History: caught both of #52's first drafts (gone at their fix) and #2's and #33's hand-kept tables; quiet on #52's merge
and on 17 recent merged PRs; #207's merge adds the real `by_package_type` table.

Gaps: Log until the `by_package_type` table comes from the registry; main has 3 matches today: the two
`by_package_type` arms in `language.rs`, and a judgement call in `calls/closure.rs`. Misses a
lone `path.ends_with(".py")`, `scripts/**`, and resolver tables kept as eslint-plugin-n's and Next's probe order. A new
family module with a neutral name is flagged until it is listed.

### `rerail-origin-ranges`

Flags calls to `host_range` or `host_span` and new `fn host_range`/`fn host_span` mappers in the native rule engine.
Place a range in its file through the document's `Origin` (`of_node`, `of_range`) or `InFile`; a new nested document
gets its own `impl Origin` beside its type. It runs on `native/src/code_rule_dsl/**/*.rs`; `origin.rs`,
`literal/offsets.rs`, `embed/segments.rs`, tests, `fn map_range` bodies and `impl Origin` blocks are left out.

History: caught the two hull callers sent back on #132's first draft and every later reintroduction on unmerged
branches; quiet on #132's merge and on 14 other recent merged PRs.

Gaps: Log because nothing on main has ever broken it; main has 0 matches today. Misses renamed mappers and hand offset
arithmetic such as `base + r.start`. Any function named `map_range` may map freely.

### `rerail-store-reads-in-documents`

Flags calls to the content store's source and tape reads (`get_source`, `get_sources_bulk`, `get_sources_by_hash_bulk`,
`get_tape`, `get_tape_with_status`, `get_tapes_bulk`, `file_documents_bulk`) outside the workspace document contract.
Load through a function in `workspace/documents.rs`, adding one there if none fits. It runs on `native/src/**/*.rs`;
`content_store/`, `workspace/documents.rs` and tests are left out. Id lookups such as `tape_by_source` pass.

History: caught the one mistake-shaped break, a copied `sql_work` source read, and went quiet on its fix; no rise on 14
recent merged PRs that touch `native/src`.

Gaps: Log because the planned facts graph stores and reads tapes on purpose, and a steer would undo that; main has 1
match today, the contract's own dropped-source fallback in `workspace/evaluate.rs`. Flags inline `#[cfg(test)]` code in
non-test files. Misses a call after `//` inside a string on the same line, and calls through a method alias or wrapper
trait.

### `rerail-walk-limits-native`

Flags Rust repository walks that restate the host's skipped folders (a list, `matches!`, match arm or comparison chain
pairing `node_modules` or `__pycache__` with another skipped name) or its limits (a max/limit/cap name set to `100_000`,
`32_000_000` or 512 MiB). Thread the host's `RepositoryIndexOptions` (`ignored_directories`, `max_files`,
`max_source_bytes`, `max_file_bytes`) into the walk. It runs on `native/src/**/*.rs`; test files are left out, and
budgets of other sizes pass.

History: caught the first draft of #52 that review sent back; its merge kept copies of the host's limits, so the merge
matches too; quiet on 19 other recent merged PRs.

Gaps: Log because the options do not reach the module graph walk yet, and threading them is a refactor; main has 3
matches today, `MAX_GRAPH_BYTES`, `MAX_GRAPH_ENTRIES` and `IGNORED_DIRECTORIES` in `module_graph.rs`. Misses
dependency checks such as `part == "node_modules" || part.starts_with('.')`, classifier arms, inline test loaders
written as `==` chains or bare `matches!`, and names in doc comments. The graph's 1 MiB per-file limit is not flagged.

### `rr-removed-guest-relations`

Flags `.rerail` rules that still query the 0.2.x guest-document relations (`guest`, `doc_role`, `doc_root`) or write `.guests off` / `.guests on`, which Rerail 0.3.0 removed (decision 0431). Replace them with `parsed(at, grammar, root)`, `guest_of(n, s)`, `guest_place(n, s, l, c)`, and `doc_grammar(d, g)`.

### `rr-legacy-place-relations`

Flags `.rerail` rules that call removed 0.2.x line-splitting relations (`src_line_lf`, `tape_line`, `split_line`, `lf_line`) or untyped engine-only place reads (`line`, `end_line`, `col`, `source`, `src_line`, `first_token`, `last_token`, `token_before`, `token_after`, `end_point`) refused in Rerail 0.3.0 (decision 0724). Replace them with the typed `document_line`, `document_source`, `node_line_number`, `node_start_column`, `node_to_first_token`, and related conversions.

### `rr-legacy-column-types`

Flags `.decl` and `.violation` columns that use the 0.2.x `loc` or `span` place aliases instead of `place` (or the concrete `node`, `line`, `token`, `match` type), and `.decl` columns typed `number` that a clause binds from a `doc`-typed core relation (`doc`, `docof`, `document_line`, etc.). Change them to `doc` and the specific place type for Rerail 0.3.0.

### `rr-engine-version`

Flags `.rerail` policy files that omit the optional `.engine "0.3.0"` header (`RR408`) or declare an outdated pre-0.3.0 engine version (`RR407`), with quick fixes to add or update `.engine "0.3.0"`.

### `rr-cross-part-reads-a-base-relation`

Flags rules deriving a `cross_file` relation (or a cross-file clause of a `staged` relation) that directly read a document base relation such as `doc`, `kind`, or `text`. Per decision 0727, extract the document's facts in a per-file relation first and join that relation in the cross-file part.

### `rr-document-columns`

Enforces decision 0729 placement declarations on `.rerail` programs: `cross_file` relations cannot declare place columns (`RR321`) or read per-file relations lacking a `doc` column (`RR320`), per-file rules can only read `cross_file` relations marked `staged` (`RR322`) and cannot mix unrelated documents (`RR303`) or run-level facts (`RR323`), and per-file `staged` relations must name their `doc` column (`RR326`).

### `rr-input-outside-repository`

Flags `.input` directives whose `filename=` parameter is an absolute path (`/…`) or climbs out of the repository (`../…`). Keep input files relative to the repository root.

### `rr-join-by-part-of-a-name`

Flags rules that join into another relation only via a part test (`split_dot`, `prefix`, `suffix`, `contains`) without an indexed key (`RR107`), forcing full-relation scans, and clauses that call `split_dot` twice on the same variable (`RR109`). Pre-split the relation once into a helper keyed by the prefix or suffix, and combine duplicate `split_dot` calls.

### `rr-no-node-crosses-files`

Flags `.rerail` declarations and clauses that pass a node, line, match, or token into the cross-file part: declaring a `cross_file` relation with a place column, putting `@place(...)` in a node column, joining located facts with an unlocated input, or recursing through an unlocated relation.

### `rr-node-span-columns`

Flags `.rerail` rules where one clause writes a node into a relation column and another clause writes a line, token, end point, or regex match into the same column (`RR201`), or where a node or match span is written directly into a `symbol`-typed column without `text(...)` (`RR202`). Give each column a single place type and convert explicitly when needed.

### `rr-recursion-carries-a-column`

Flags recursive rules that carry a column whose only use inside the recursive step is looking up a coarser value (`RR105`), and multi-relation recursive cycles carrying an unread bounded hop counter column (`RR110`). Carry the mapped value directly or factor the hop gate into a single demand relation.

### `rr-strlen-of-a-text`

Flags clauses that bind `text(n, t)` and use `t` solely as the argument to `strlen(t)`. Using `@text_len(n)` counts the characters directly in the source without interning a string per node.

### `rr-substr-sql-numbering`

Flags `@substr` calls written with SQLite numbering: starting at `1` (`RR102`), starting at `@length(h) + 1` (`RR103`), omitting the third length argument (`RR104`), or slicing past a prefix with `@substr(t, @strlen(h), ...)` instead of `t = cat(h, rest)` (`RR111`). In `.rerail`, `@substr(s, start, len)` is 0-based and always takes three arguments.

### `rr-walk-costs`

Flags rules that join a `within(u, s)` subtree walk on a symbol name without a `.shape` directive (`RR301`), recursive walks seeded from every row or a catch-all `kind(x, k)` with only `!=` exclusions when readers query a narrow subset (`RR302`), and rare-within-common `within(c, s)` subtree walks (such as `class_definition` inside `function_definition`) without `.shape within bound c` (`RR305`).

### `rr-whole-file-regex`

Flags rules that pull a file's root node (`module`, `program`, `source_file`, etc.) into `text(n, t)` and run a regex or substring scan (`@instr`, `contains`) over `t` (`RR105`), run a capturing regex over the root node (`RR106`), or materialize `text(n, s)` solely to test a non-capturing regex instead of matching the node in place (`RR108`).

### `rr-loop-invariant-in-recursion`

Flags recursive rules that link a wave variable to a non-recursive node through `nearest`, `nearest_in_field`, or `within` and filter that node with non-recursive predicates inside the recursive clause (`RR501`). Precompute the invariant edge relation outside the recursion so the tree walk runs once instead of on every wave.

### `rr-nearest-in-field`

Flags `nearest(n, a, S)` paired with `field(a, "F", p)` and direct `within(n, p)` (or `nearest(n, a, S, p)` with `field(a, "F", p)`) (`RR502`), and `nearest(n, a, S)` paired with `child(a, p, _)` and direct `within(n, p)` (`RR503`). Use `nearest_in_field(n, a, S, "F")` or four-argument `nearest(n, a, S, p)` to avoid redundant subtree checks.

### `rr-unscoped-ast-helper`

Flags non-recursive internal helpers that scan every `identifier`, `attribute`, `type_parameter`, `string`, or `call` with text/regex work when every caller already narrows the node (`RR504`), and `nearest(t, a, ...)` clauses with `t` unbound (`RR505`), which force full `NearestFromAnc` subtree walks instead of O(1) upward climbs.

### `rr-no-inline-projection`

Flags single-clause projection helpers over wide or staged/cross-file relations that are read by multiple clauses without `no_inline` (`RR506`), multi-wildcard probes (`>= 2` wildcards) on `staged`/`cross_file` relations (`RR507`), and node-level clauses joining `docof`/`doc` paths with multiple `staged`/`cross_file` relations (`RR508`).

### `rr-quadratic-self-join`

Flags four O(n^2) self-join idioms that can be rewritten in linear time: negated argmin/shortlex self-joins (`RR509`, use `min` or `.lattice`), universal-negation self-joins (`RR510`, compare `count`s), duplicate-existence self-joins (`RR511`, compare distinct count vs total count), and range-emptiness `count : { ..., m > a, m < j } = 0` checks inside pair loops (`RR512`, precompute `min m > a`).

### `rr-dynamic-regex`

Flags `match`, `match_all`, `match_group`, and `@rx_*` calls whose regex pattern is built dynamically from runtime variables with `cat()` or `@concat()` (`RR513`), defeating the compiled regex cache and risking unescaped metacharacters.

### `rr-kind-disjunction-explosion`

Flags `kind(n, "a") ; kind(n, "b") ; ...` or `kind(n, k), (k = "a" ; k = "b" ; ...)` disjunctions with 3 or more branches inside clauses with surrounding joins (`RR514`), which duplicate every join once per branch. Replace them with a constant fact table and `kind(n, k), table(k)`.

### `rr-stage-and-cross-hygiene`

Flags four staging and cross-file boundary issues: redundant `staged` qualifiers in policy files with no per-file reader (`RR515`), unstaged non-place relations read by both `staged`/`cross_file` and per-file rules (`RR516`), non-staged `cross_file` relations with a `doc` column discarded with `_` by every reader (`RR517`), and wide (`>= 4` column) tagged-union relations padded with `""` (`RR518`).

### `rr-value-type-by-text`

Flags clauses that join `value(n, v)` or `static_value(n, v)` with `value_type(v, t)` (`RR520`). Because `value_type` keys on decoded text, `"12"` and `12` collide and containers have no row; use `value_type_of(n, t)` or `static_value_type_of(n, t)` instead.

### `rr-violation-template-and-guest-place`

Flags unescaped `{...}` placeholders in `.violation` message strings that do not match a declared column, valid accessor (`.line`, `.file`, `.name`), or `{rel(col)}` call (`RR521`), and clauses that report a node from a `parsed(...)` guest tree directly as a `.violation`'s place without mapping back via `guest_of` (`RR522`).

### `rr-aggregate-pitfalls`

Flags `min` and `max` aggregates over `symbol`-typed variables (`RR523`), which compare opaque symbol-table intern IDs instead of lexicographic string order, and clauses that bind two distinct aggregates to the same variable (`RR524`), which should bind two distinct variables and compare them explicitly.

### `engine-device-addresses`

Flags Rust code under `native/` that stores a `device_address()` or pointer-cast address into a record read by a device instead of encoding a block reference (`descriptor::refer`, decision 0740). Comparisons, `is_some()`, tests, and lines explicitly marked `// address (0740): …` pass.

### `engine-block-copies-kept`

Flags code in the `blocks` and `delta_*` engine crates that copies rows out of block views (`Runs`, `View`, `Projected`, etc.) into host collections (`Vec`, `Map`) rather than reading them in place.

### `engine-block-layout-fields`

Flags `unsafe impl Pod` types in `blocks` and `delta_*` that declare architecture-dependent (`usize`, `isize`) or address-bearing (pointer, reference) fields. Use fixed-width integer types (`u32`, `u64`, etc.) for portable on-device and on-disk layouts.

### `engine-host-computes-over-blocks`

Flags host loops in `blocks` and `delta_*` that iterate over block rows or trace layers directly (`r.len()` / `r.get(...)`) rather than running an operation placed by the executor.

### `engine-host-hashes`

Flags host-side hashing calls (`BlobId::of`, `Sha256::digest`, `hash_bytes`) in production code of `blocks` and `delta_*`; blob hashing belongs in a batched runner-placed operation.

### `engine-host-never-sorts`

Flags host-side slice/Vec sorting calls in production code of `delta_core`, `delta_exec`, `delta_device`, and `delta_twins` (outside `#[cfg(test)]` / `test-hooks` and `delta_twins/src/sort.rs`). The executor consumes runs as they lie and delegates sorting to the program.

### `engine-no-128bit-clif-vectors`

Flags hardcoded 128-bit Cranelift IR vector types (`types::I8X16`, `I16X8`, `I32X4`, `I64X2`, `F32X4`, `F64X2`) outside tests so JIT code parameterizes vector width by target (128 / 256 / 512 bits).

### `engine-no-128bit-simd-lanes`

Flags 128-bit SIMD types and aliases (`Simd<u8, 16>`, `u8x16`, `u32x4`, `i64x2`, `uint8x16_t`, `__m128i`) in engine crates outside the dedicated SIMD backend crates. Use wide generic shapes (`Simd<u8, 64>`, `u8x64`, `rerail_ukl_lanes::wide_ops`).

### `engine-no-device-readback`

Flags device-to-host readback calls (`sync_host`, `sync_host_range`, `drop_copy`) in `delta_*` production code outside the directory's explicit host-boundary methods. Leave device output resident in device memory.

### `engine-no-git-processes`

Flags `std::process::Command::new(...)` calls launching `git` inside the `blocks` and `delta_*` crates. Read Git data in-process through `gix`.

### `engine-no-global-state`

Flags mutable process-wide or thread-local state (`static mut`, `Atomic*`, `Once*`, `Cell`, `Mutex`, `thread_local!`) in production code of `delta_core`, `delta_exec`, `delta_device`, and `delta_twins`. Immutable constant `static` tables and `#[cfg(test)]` state pass.

### `engine-no-language-labels`

Flags hardcoded language labels (`"python"`, `"rust"`, `"typescript"`, etc.) in production code of the generic `blocks` and `delta_*` crates so core storage and execution stay language-agnostic.

### `engine-no-machine-paths`

Flags hardcoded `/Users/<user>/...` or `/home/<user>/...` paths in `blocks` and `delta_*` Rust files, including tests. Use `std::env::temp_dir()` or relative fixture paths instead.

### `engine-no-opt-out-marks`

Flags inline opt-out comments (`// copy: …`, `// copy (0353 step N)`, `// host point: …`, `// zeroing: …`) in `blocks` and `delta_*`, including tests. Rules classify code structurally rather than via opt-out comments.

### `engine-no-raw-neon-or-arch-simd`

Flags direct NEON/SSE/AVX arch SIMD imports and intrinsics (`vld1q_u8`, `_mm_loadu_si128`, `vmull_p64`, etc.) outside `rerail_simd`, `rerail_simd8`, and `rerail_ukl_*`. Scalar hints such as `_mm_prefetch` and `_rdtsc` pass.

### `engine-no-zeroing-on-hand-out`

Flags memory zeroing (`std::ptr::write_bytes(..., 0, ...)`, `alloc_zeroed`, `.fill(0)`) in the block allocator, rooms, chunks, regions, flat arena/pool, and slabs. Hand out memory as it lies and initialize only what is written.

### `ukl-join-one-candidate-walk`

Flags `join_stages.uglykl` functions that walk `cand_next` in more than one loop body (`UKL101`) or call a `cand_next`-walking `UKL_INLINE` helper from multiple sites (`UKL102`), preventing M1 GPU backend 8-bit loop-exit numbering overflows.

### `ukl-sweep-one-walk`

Flags `batch_runtime.uglykl` when the `#ifdef SWEEP` build invokes `run_task(...)` from more than one site (`UKL104`). Each call site inlines the interpreter and super-linearly inflates GPU register allocation compile time.

### `rerail-test-deterministic-waits`

Flags unit tests under `test/` that wait on fixed wall-clock sleeps (`delay(N)` / `sleep(N)` / `setTimeout` promise
sleeps of 100 ms or more followed by an assertion, or clock-only polling loops) or `vi.waitFor` / `expect.poll` calls
accumulating multiple real timer ticks (`>= N` calls on a spy or counter). Use `vi.useFakeTimers()` (scoping `toFake`
across non-fakeable OS/native seams) or await an explicit event or callback instead (see `docs/testing.md`). Short
sleeps inside real I/O polling loops, `Promise.race` timeout deadlines, sleeps under 100 ms, and event-driven
`vi.waitFor` waits on a single state transition or a small exact call count (fewer than 3 calls; `toHaveBeenCalledTimes(N)`
with `N >= 3` counts as tick polling) pass.

History: Built on #667 (`test/daemon/remote-sink.test.ts` 300 ms / 600 ms sleeps), #1327 (`native-session-server.test.ts`
and `engine-service-runtimes.test.ts` waiting on five real 250 ms timer ticks), and #1520 (`test/daemon/tray.test.ts`
fixed `delay()` calls). Verified against the `rerail-test` golden evaluation suite in `packs/rerail/upstream/rerail-test/`.

Gaps: 0 matches across the repository. Misses sleeps under 100 ms and timers wrapped in helpers imported from another file whose name does not indicate a sleep.

### `rerail-test-no-wall-clock-ratio`

Flags tests under `test/` and `integration/` that assert upper bounds on measured wall-clock durations or timing ratios
(`performance.now()`, `Date.now()`, `process.hrtime()`, `process.uptime()`, or local timing helpers). Guard
performance with deterministic work counts (SQL statements, rows read, filesystem syscalls, subprocess spawns) instead
of load-sensitive elapsed-time checks (see `docs/testing.md`). Polling-wait deadlines, lower-bound checks, fake-timer
clocks, and Vitest test-runner timeouts pass.

History: Built on #1050 (`test/engine/secret-scrub.test.ts` linear-time ratio assertion), #1054
(`test/engine/audit/audit-rule-provenance.test.ts` 20-25 ms SQLite read assertions fixed in #1055), and #1490
(`test/daemon/daemon-tls.test.ts` 1 s `performance.now()` assertion). Verified against `packs/rerail/upstream/rerail-test/`.

Gaps: 0 matches across the repository. Misses a timing returned by a helper imported from another file whose name does not indicate timing.

### `rerail-test-use-stub-user-home`

Flags tests under `test/` and `integration/` (excluding `support/` helper directories) that stub `HOME` or
`USERPROFILE` directly via `vi.stubEnv`, `process.env`, `Reflect.set`, or `Object.assign` instead of calling
`stubUserHome` from `test/support/user-home.ts`, which moves both variables so Windows never reads or writes the real
profile. Unsetting (`undefined` / `""`), platform-precedence tests that set `HOME` and `USERPROFILE` to different paths,
child-process `env` objects, and reads of `process.env.HOME` pass.

History: Built on #1143 (`git-locate.test.ts`), #1221 (`git.test.ts`), #1472 (`setup-json.test.ts`), and #1520
(`tray.test.ts`). Verified against `packs/rerail/upstream/rerail-test/`.

Gaps: 0 matches across the repository. Misses dynamic property keys computed outside a local constant, loop, or helper call.

### `rerail-no-todo-comments`

Flags deferred-work comment markers (`TODO`, `FIXME`, `XXX`, `TO-DO`, `TO DO`) across repository code in TypeScript,
JavaScript (`src/`, `journeys/`, `test/`, `integration/`, `scripts/`, `conformance/`, `ui/`, `e2e/`, `benchmark/`,
`tools/`) and Rust (`native/src/`, `native/crates/`, `native/examples/`, `native/fuzz/`, `native/lab/`,
`native/wasm/`, `native/build.rs`, `tray/`, `accel/`, `tools/`, `scripts/`), excluding declaration files, generated
files, fixtures, top-level `packs/`, `native/vendor/` and `node_modules/`. Catches evasion shapes that slip past naive `// TODO:` matching, including bare `//todo`,
punctuated `// TODO.`, parenthesized issue or author tags (`// TODO(#1568): …`, `// TODO(alice) …`), bracketed tags
(`// [TODO] …`, `// FIXME [jeff] …`), hyphen/hash tags (`// TODO-1234: …`, `// FIXME-jeff: …`, `// TODO#12 …`), extra
slashes, stars or bangs (`/// TODO …`, `//! XXX: …`, `/*!todo … */`), `@todo`, hyphenated/spaced forms (`// to-do: …`,
`// TO DO: …`), mid-line clause markers (`// Works for now, TODO follow …`, `// … (TODO)`), directive-followed markers
(`// @ts-expect-error TODO: …`), and marker lines inside multi-line block/JSDoc comments.
Inspects comment AST nodes only, so string literals, template literals, regex literals, identifiers (`todo`, `todos`,
`todoList`, `it.todo`), marker-word lists (`TODO, FIXME and XXX`), wrapped prose continuations and prose discussing
marker words (`TODO comments`, `FIXME tags`, `Todo lists …`, `what the model is asked to do:`) pass.

History: Built on the parenthesized `// TODO(PR …)` comments in `journeys/support/candidate-features.ts` (#1045, #1198,
#1232, #1295, #1298).

Gaps: 0 matches across the repository. Misses a bare marker followed by one of the prose-about-markers nouns used as a
verb (such as `// TODO comment out this branch`) and non-code files (`packs/`, `forest/`, Markdown).

### `rerail-test-no-duplicate-blocks`

Flags runs of 10 or more counted implementation lines under `src/` (`*.ts`, `*.tsx`, `*.js`, `*.mjs`, `*.cjs`,
excluding declaration files, generated files, fixtures and tests) whose whitespace-normalized text appears again in the
same file or in another file in scope. Re-indented copies and copies with added blank lines or comments still match;
each copy is reported once at its first duplicated line, listing the other copies' locations. Windows with fewer than
4 implementation lines (such as import lists, type declarations, case labels and data tables), windows touching lines
inside a multi-line template literal (such as inline worker source strings), and migration step `up` methods pass.

History: Built on #1547's duplicated helper blocks between `src/engine/rr/rr-edit-checks.ts` and
`src/engine/rr/rr-local-checks.ts`. Verified against `packs/rerail/upstream/rerail-test/`.

Gaps: Log because 17 legacy duplicate copies across 11 files remain under `src/` today. Catches exact normalized Type-1
copies; copies that rename identifiers or reorder statements wait on Type-2 / Type-3 clone primitives.

### `rerail-test-no-hand-rolled-log-dedup`

Flags bespoke per-module, closure-captured, static, or per-instance flags, sets, maps, and last-message latches under
`src/` (`*.ts`, `*.tsx`, excluding `src/engine/storage/stored-list.ts`, declaration files, and tests) whose only job is
to stop an error log from repeating. Reports the write that records "already logged" across early-return gates,
if-gated writes, log-then-record latches, and snapshot gates, including recovery-logged flags and sets with selective
cleanup loops. Leaves alone `nameOnce` itself and its callers, plain error logs, per-call local state, one-shot info or
tip notices on `console.log`, threshold warnings, teardown and reentrancy guards, state that drives behavior elsewhere,
and genuine circuit or retry breakers managing backoff, counters, or reconnect timers.

History: Built on #813, #974, #1143, and #1327 (`src/runtime/runtime.ts`'s multi-field `#controlErrors` dedup).
Verified against `packs/rerail/upstream/rerail-test/`.

Gaps: Log because 19 legacy hand-rolled error-log dedup sites remain under `src/` today. Misses check-and-write helper
indirections, file-local log wrappers whose name is not a log verb, and counter-as-once latches (`#misses += 1`).
