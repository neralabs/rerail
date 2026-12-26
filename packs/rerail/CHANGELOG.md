# @neralabs/rerail-pack-rerail

Every notable change to this rule pack, latest first. Each release says how many rules the pack ships, then lists its changes, rule by rule, under Added, Changed, Deprecated, Removed, Fixed and Security, as in [Keep a Changelog 1.1.0](https://keepachangelog.com/en/1.1.0/); releases from before the pack's notes took that format list them without those headings. There are two differences: a heading reads `## <version> (<date>)` rather than `## [<version>] - <date>`, and changes waiting for the next release are [changesets](../../.changeset/README.md), so there is no `## Unreleased`.

Versions are numbered as in [Semantic Versioning](https://semver.org/spec/v2.0.0.html), which promises nothing about compatibility below 1.0.0. Below 1.0.0 a version's minor follows the Rerail line it needs (0.2.x needs Rerail 0.2 or newer), and a patch can add, change or remove rules, so read the notes before you update.

## 0.3.2 (2026-12-26)

86 rules, all on by default.

### Added

- `rerail-test-no-duplicate-blocks` (starts in Log): Extract blocks of 10 or more duplicated lines into one shared helper instead of copy-pasting them within or across files.
- `rerail-test-no-hand-rolled-log-dedup` (starts in Log): Don't keep a flag, set or map only to stop an error log from repeating; log the failure plainly or use nameOnce.

## 0.3.1 (2026-12-16)

84 rules, all on by default.

### Changed

- The pack now says which languages it is for, which the dashboard's Add rule packs files it under, and each of its rules carries tags the dashboard's search and Tag filter find it by. The pack needs Rerail 0.3.1 or newer.

## 0.3.0 (2026-12-15)

84 rules, all on by default.

### Added

- `engine-block-layout-fields` (starts in Steer): Give a block's layout (a Pod type) fixed-width fields and no addresses: no usize, isize, pointer or reference.
- `engine-device-addresses` (starts in Steer): Store a block reference (descriptor and offset) instead of a raw device address in any record a device reads.
- `engine-host-never-sorts` (starts in Steer): Leave every sort to the program: the delta executor and its device runner take runs as they lie and sort nothing.
- `engine-no-128bit-simd-lanes` (starts in Steer): Use wide generic SIMD shapes (64-byte Simd, Simd8x64, or rerail_ukl_lanes wide_ops) instead of hardcoded 128-bit NEON or SSE lane widths.
- `engine-no-device-readback` (starts in Steer): Leave what a device wrote in the device's memory: no flush or launch brings a block back to the host.
- `engine-no-git-processes` (starts in Steer): Read a repository through gix: the engine starts no git process.
- `engine-no-global-state` (starts in Steer): Keep the delta executor and its twins free of process state: no mutable static, cell, lock, atomic or thread-local.
- `engine-no-language-labels` (starts in Steer): Keep languages out of the new engine's generic layers: no language label in the blocks, the delta executor or its twins.
- `engine-no-machine-paths` (starts in Steer): Name no machine in the tree: no home directory or user's path in the engine's Rust, tests included.
- `engine-no-opt-out-marks` (starts in Steer): Write no opt-out comment mark that excuses code from an engine rule, such as copy, host point, or zeroing comments.
- `engine-no-raw-neon-or-arch-simd` (starts in Steer): Use the engine's generic SIMD crates (rerail_simd, rerail_simd8, rerail_ukl_lanes::wide_ops) instead of raw NEON or ISA-specific arch SIMD intrinsics.
- `engine-no-zeroing-on-hand-out` (starts in Steer): Hand out memory as it was: the block allocator, rooms, chunks and regions never zero what they give.
- `rerail-command-sigil` (starts in Steer): Take the command sigil a coding agent types from its adapter capabilities, not from a Codex test or a slash hard-coded before a Rerail command in text a Codex user can read.
- `rerail-conformance-boundary` (starts in Steer): Keep conformance independent of the authoring path: run programs through its command runner, import nothing from the pack-data or upstream scripts or pack generators, and hold no recorders.
- `rerail-fixtures-root` (starts in Steer): Use the fixtures_dir and oracle macros to reach the fixtures directory from Rust code in native, not relative paths or the oracles variable; only they follow its override.
- `rerail-generator-placement` (starts in Steer): Keep scripts in packs or the engine sources that write committed files under scripts/generate, not beside their output; fixtures, upstream oracles and tests are exempt.
- `rerail-git-no-lazy-fetch` (starts in Steer): Start Git in Rerail's source only through the engine's Git module, with lazy fetch off; otherwise a partial clone fetches missing objects from its remote.
- `rerail-no-todo-comments` (starts in Steer): Ban TODO, FIXME, XXX and to-do comments in repository code; implement the deferred work or tell the user why it could not be done.
- `rerail-pack-data-runtime-names` (starts in Steer): Take a pack-data recipe's tool runtime from the upstream runtime its gates manifest names, never a versioned name written or built in the recipe, so a version bump reaches it.
- `rerail-pack-data-through-publish` (starts in Steer): Publish pack data through the publish workflow.
- `rerail-pack-package-names` (starts in Steer): Build and parse rule pack npm package names and install folders through the rule pack catalog's naming helpers instead of spelling out the pack name prefix in code.
- `rerail-pack-rule-test-placement` (starts in Steer): Keep a test of one or a few code rules of a single pack in the code-rule tests' pack-rules folder; engine-feature, pack-wide and conversation-rule tests stay where they are.
- `rerail-provenance-writers` (starts in Steer): Leave licence records to their owners: write per-file provenance only through the shared writer, never write a project's licence record, and keep no second Not copied parser or copyleft list.
- `rerail-rule-documents-in-packs` (starts in Steer): Keep code and conversation rules in a pack's rules or candidates folder and rule drafts out of the repository; engine test inputs belong under fixtures.
- `rerail-session-paths` (starts in Steer): Resolve a session's storage root and model path in one place and pass them in, instead of re-reading the environment or rebuilding the defaults; copies disagree.
- `rerail-test-deterministic-waits` (starts in Steer): Avoid fixed wall-clock sleeps and multi-tick real-timer polling in unit tests; use fake timers or await an explicit event.
- `rerail-test-no-wall-clock-ratio` (starts in Steer): Avoid asserting wall-clock durations or timing ratios in tests; guard performance by counting deterministic work instead.
- `rerail-test-use-stub-user-home` (starts in Steer): Use the shared stubUserHome helper in tests instead of stubbing HOME or USERPROFILE directly; it moves both so Windows never sees the real profile.
- `rerail-ui-color-tokens` (starts in Steer): Use Nera's design tokens for dashboard colours instead of raw colour values, and don't redefine a Nera token outside its generated sheet.
- `rerail-walk-limits` (starts in Steer): Take a TypeScript repository walk's skipped folders and file and byte limits from the code rule enforcer instead of restating them; budgets for other inputs may differ.
- `rr-aggregate-pitfalls` (starts in Steer): Avoid min/max aggregates over symbol columns that compare intern IDs and avoid binding two aggregates to the same variable.
- `rr-cross-part-reads-a-base-relation` (starts in Steer): Keep a cross-file relation's rule from reading a base relation directly: derive the facts in a per-file relation and join that.
- `rr-document-columns` (starts in Steer): Placement is declared, never inferred: a cross-file relation reads relations that name their document, holds no place, and a per-file rule reads it only when staged.
- `rr-input-outside-repository` (starts in Steer): A rule's input file is read from outside the repository: an absolute path, or one that climbs out of it.
- `rr-join-by-part-of-a-name` (starts in Steer): Key a relation by its prefix or suffix instead of joining through a part test, and avoid duplicate split_dot calls on one name.
- `rr-legacy-column-types` (starts in Steer): Replace 0.2.x loc and span place aliases with place, node, line, token, or match, and declare document columns as doc instead of number.
- `rr-legacy-place-relations` (starts in Steer): Replace removed 0.2.x line relations and untyped engine-only place reads with typed document_line, node_line_number, and place conversions.
- `rr-no-node-crosses-files` (starts in Steer): Keep nodes, lines, matches, and tokens out of cross_file declarations, cross-file inputs, and unlocated recursions.
- `rr-node-span-columns` (starts in Steer): Keep each relation column to one type: never mix nodes with spans or place a node or match directly into a symbol column.
- `rr-recursion-carries-a-column` (starts in Steer): Avoid carrying a redundantly mapped key or an unread hop counter column across recursive steps.
- `rr-removed-guest-relations` (starts in Steer): Replace removed 0.2.x guest, doc_role, doc_root relations and guests directives with parsed, guest_of, guest_place, and doc_grammar.
- `rr-strlen-of-a-text` (starts in Steer): Use @text_len(n) instead of interning a node text solely to measure its length with strlen.
- `rr-substr-sql-numbering` (starts in Steer): Avoid SQL-style @substr indexing or arity and prefer cat() prefix decomposition over slicing by prefix length.
- `rr-value-type-by-text` (starts in Steer): Use value_type_of(n, t) or static_value_type_of(n, t) instead of joining value(n, v) with value_type(v, t), which conflates string and number literals.
- `rr-violation-template-and-guest-place` (starts in Steer): Check violation message placeholders against declared columns and avoid reporting embedded guest nodes directly as violation places.
- `rr-whole-file-regex` (starts in Steer): Avoid interning whole-file text for regex or substring scans and avoid materializing node text just to run a non-capturing regex.
- `ukl-join-one-candidate-walk` (starts in Steer): Keep each UKL join candidate walk to one loop body and one call site so the GPU backend does not overflow 8-bit loop-exit numbering.
- `ukl-sweep-one-walk` (starts in Steer): Reach run_task from a single call site in the UKL label sweep build so inlining does not inflate GPU register allocation compile time.
- `engine-block-copies-kept` (starts in Log): Read a block's data where it lies: the engine keeps no second structure of its own that readers read instead.
- `engine-host-computes-over-blocks` (starts in Log): Compute over a relation's rows, a trace's layers or a tape in an operation the runner places: the host loops over none of them.
- `engine-host-hashes` (starts in Log): Hash blobs in an operation, every blob of the run in one launch, placed by the runner: the host hashes nothing.
- `engine-no-128bit-clif-vectors` (starts in Log): Avoid hardcoding 128-bit Cranelift vector types (types::I8X16, I16X8, I32X4, I64X2, F32X4, F64X2) in JIT compilers: parameterize vector width by the target (128 / 256 / 512 bits).
- `rerail-conformance-pinned-data` (starts in Log): Read only pinned test data and samples in conformance; avoid network calls and programs that download or install.
- `rerail-fixed-value-lists` (starts in Log): Derive host, audit scope, mode, status and failure code, rule mode and pack category lists from their shared constants instead of restating the values.
- `rerail-grammar-node-kinds` (starts in Log): Name a grammar's node kinds only on its family's Engine Adapter or in the family's own modules; shared engine code reads them from the adapter.
- `rerail-home-file-names` (starts in Log): Build each list of the Rerail home's files from the file-name constants their writers export, not by spelling the names again; a hand-kept list misses the next file a writer adds.
- `rerail-home-file-paths` (starts in Log): Take the Rerail home's active-version link, versions folder, update record and launcher paths from the updater instead of joining their names onto the home again.
- `rerail-host-sdk-imports` (starts in Log): Import coding-agent SDKs and Pi's tool schema library only under src/hosts; shared layers describe the host surface they need with their own types.
- `rerail-language-branching` (starts in Log): Branch on a language, family or embedding only in its Engine Adapter, embedder, the registry or the family's own modules; elsewhere ask the adapter or read the registry.
- `rerail-language-facts-from-registry` (starts in Log): Take file suffixes and language names from the language registry or its generated tables, not a hand-kept list in shared engine or host code; a family's own modules may keep theirs.
- `rerail-no-address-as-integer` (starts in Log): Never store a pointer or device address in a block or buffer, turn one into an integer, or write an unchecked unsafe impl Pod; use block offsets, Refs, and checked Pod macros.
- `rerail-no-address-in-kernels` (starts in Log): Keep pointers out of sized kernel memory records and never cast between pointers and integers; address blocks through offsets and bound block references.
- `rerail-no-code-execution` (starts in Log): Read a rule pack's match and a repository's config as data without running their code, and install packs with npm's lifecycle scripts turned off.
- `rerail-no-message-classification` (starts in Log): Classify a failure by its code or a shared constant, not by another Rerail component's message wording, in TypeScript and Rust; build steer notices from structured rule data.
- `rerail-origin-ranges` (starts in Log): Use the Origin trait to place ranges of parsed literals and embedded programs in their file, not host_range or host_span mappers; those widen or misplace reported spans.
- `rerail-pack-data-helper-copies` (starts in Log): Import the shared pack-data helpers in an upstream generator instead of defining a copy of one, and fake the upstream test working directory only through the shared helper.
- `rerail-start-state` (starts in Log): Turn a checkout's status into a start state, or decide from one whether Rerail runs, only through src/runtime/repository-start.ts, outside engine and activation code; copies drift.
- `rerail-store-reads-in-documents` (starts in Log): Read a stored file's source or tape only through the workspace document contract, not by calling the content store from other engine code.
- `rerail-table-probes-in-storage` (starts in Log): Keep checks for whether a table or column exists in Rerail's database inside the storage layer; one place then decides what a read-only open can read.
- `rerail-ui-api-precedence` (starts in Log): Show what the rules API says decides each rule setting in the dashboard, rather than ranking or building those deciders in the page; the engine owns precedence.
- `rerail-ui-pure-modules` (starts in Log): Keep the dashboard's pure derivation modules free of network, storage and DOM work and of imports of the modules that do it; they stay testable without a browser.
- `rerail-walk-limits-native` (starts in Log): Pass a Rust repository walk its skipped folders and file and byte limits in the host's index options instead of restating them; budgets for other inputs may differ.
- `rerail-workflow-script-facts` (starts in Log): Take hook paths, what core ships, tool-pack lists and per-pack needs in workflows from the code and data that own them, not hand-kept copies or name tests; copies go stale.
- `rerail-workflow-shared-conditions` (starts in Log): Decide the release pull request skip once per workflow, in one job output every job reads, instead of repeating the branch test in each job.
- `rr-dynamic-regex` (starts in Log): Avoid building regex patterns dynamically with cat() or @concat() from runtime variables because each row recompiles the regex.
- `rr-engine-version` (starts in Log): Declare the target Rerail engine version on every policy file and update pre-0.3.0 engine headers to 0.3.0.
- `rr-kind-disjunction-explosion` (starts in Log): Replace multi-branch kind() or kind-name disjunctions with a small constant fact table to avoid multiplying surrounding joins.
- `rr-loop-invariant-in-recursion` (starts in Log): Precompute loop-invariant tree walks and filters outside recursive clauses instead of repeating them on every wave.
- `rr-nearest-in-field` (starts in Log): Combine nearest() with an enclosing field() or child() and within() check into nearest_in_field() or four-argument nearest().
- `rr-no-inline-projection` (starts in Log): Mark shared projection helpers no_inline, avoid wide multi-wildcard probes on staged or cross-file relations, and factor repeated doc-to-path lookups.
- `rr-quadratic-self-join` (starts in Log): Replace quadratic self-joins for argmin, universal negation, duplicate detection, and gap checks with aggregates or lattices.
- `rr-stage-and-cross-hygiene` (starts in Log): Keep staged and cross-file boundaries clean by avoiding redundant staging, dual staged/unstaged reads, unused doc columns, and wide tagged unions.
- `rr-unscoped-ast-helper` (starts in Log): Scope broad AST text helpers to their callers' nodes and always bind the first argument of nearest() to avoid full subtree walks.
- `rr-walk-costs` (starts in Log): Walk trees and recursions from the narrow side, avoid catch-all kind seeds, and constrain rare-within-common subtree walks.

### Changed

- Updated rules for Rerail 0.3.0's declared cross-file placement, typed document and place columns, and explicit guest relations; this release requires Rerail 0.3.0 or newer.
