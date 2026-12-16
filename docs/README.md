# Documentation

## Using Rerail
Install Rerail, write rules, and see what it does in a session.

- [getting-started.md](getting-started.md): where to start, why Rerail works, and how to find, write, test and tune
  your first rules
- [installation.md](installation.md): requirements, what set-up asks and changes, updating, starting, stopping,
  removal, and what Rerail runs on
- [how-setup-works.md](how-setup-works.md): each set-up step and what it writes, the managed-installation layout, the
  database, updates and removal
- [troubleshooting.md](troubleshooting.md): what you see when set-up or Rerail goes wrong, and what to do
- [how-rerail-checks.md](how-rerail-checks.md): how Rerail checks an agent's edits, what a rule is under the hood, what
  happens when a fix breaks another rule, how packs relate to your linters, and architecture rules
- [reference.md](reference.md): rules and their configuration, the database, updates, the daemon and its API, audits
- [distribution-model.md](distribution-model.md): how the package is distributed and updated
- [writing-rules.md](writing-rules.md): which rules are worth having; suggesting, writing, testing and tuning one with
  `/rerail-create` and `rerail rules evidence|test|add`; the `.engine` header and bringing `.rerail` rules up to 0.3.0;
  keeping a rule to one worktree with `.rerail/rules/`
- [rule-scoping.md](rule-scoping.md): global, project and repository rules
- [tool-call-rules.md](tool-call-rules.md): rules over the commands an agent runs
- [path-and-text-rules.md](path-and-text-rules.md): code rules over file text and paths, which files they read, and
  rules that a file should not exist
- [architecture-rule-examples.md](architecture-rule-examples.md): design rules that maintainers of Sentry, Home
  Assistant, Zulip, Immich, n8n, VS Code, rust-analyzer, Zed, uv, Nextcloud, Laravel apps and Synapse enforce in
  review, each as a tested rule, plus React wrapper rules and what a rule can and cannot see
- [code-rule-dsl-reference.html](code-rule-dsl-reference.html): every construct of the `rerail.policy/v1` code-rule
  DSL. Hand-written prose with generated regions; see `scripts/generate/README.md`.
- [in-session-surfaces.md](in-session-surfaces.md): what Rerail shows inside a coding-agent session
- [privacy.md](privacy.md): what Rerail sends over the network, what it stores locally, and how to delete it
- [threat-model.md](threat-model.md): who can attack Rerail and through what, each threat's mitigations, and what
  remains
- [internal-testing.md](internal-testing.md): unreleased features and where each surfaces
- [headless-scan.md](headless-scan.md): `rerail scan` of a checkout for CI, with no daemon or session, and its
  `rerail.scan/1` report (internal testing)
- [remote-sink.md](remote-sink.md): sending this machine's Rerail data to a remote you add, its protocol, and what
  stays on disk (internal testing)

## Rules, packs and languages
How rule packs are built, ported, checked and extended.

- [rule-syntax/git.md](rule-syntax/git.md): query commit history and Git objects in native `.rerail` rules
- [rule-packs.md](rule-packs.md): packs, matching and recommendation, the shipped packs, and a repository's own rules
- [pack-format.md](pack-format.md): pack layout, pack data, provenance records and the validation contract
- [rule-dimensions.md](rule-dimensions.md): slicing rules across packs by risk, layer, severity and hazard, the values,
  and the side packs they lead to
- [upstream.md](upstream.md): upstream snapshots and pack data, samples and their licences, new snapshots, the
  publish workflow, upstream releases and bumps, and CI
- [conformance/README.md](../conformance/README.md): the conformance check every shipped ported rule passes, its pull
  request comment, divergences, and promoting a candidate
- [language-packs.md](language-packs.md): the language registry, statuses, and how to start a pack
- [adding-rules-to-a-pack.md](adding-rules-to-a-pack.md): adding rules written for Rerail or ported from a tool, who
  does what, the steps for each kind, the Conformance comment, promotion and demotion, and maintainers' publish steps

## Release
How core and packs are published.

- [release.md](release.md): how core and its engine packages are built, versioned and published
- [publishing-a-new-pack.md](publishing-a-new-pack.md): runbook for a pack's first npm publish and its trusted
  publisher
- [publishing-the-engine-packages.md](publishing-the-engine-packages.md): runbook for the first npm publish of the six
  engine packages and their trusted publishers
- [environment-matrix.md](environment-matrix.md): the operating systems a release is installed and exercised on, and
  what each run checks

## Repository
How the project is run and laid out.

- [GOVERNANCE.md](GOVERNANCE.md): participation, maintainers and decision-making
- [repository-structure.md](repository-structure.md): layout rules and the structure gate (`npm run check:structure`)
- [testing.md](testing.md): how to choose the right test layer, keep tests fast and deterministic, and evaluate tests in review
- [pull-request-rubric/README.md](pull-request-rubric/README.md): what a pull request built by a coding agent is checked
  against before review, line by line (a draft under the maintainers' review)
- [testing-rubric/README.md](testing-rubric/README.md): scoring specification for evaluating tests in a pull request
  (a draft)

## Design notes
Internal designs for contributors.

- [Git inputs and the rule library](final-shape/notes/git-inputs/design.md): proposed Git source and metadata interfaces,
  native contracts, and Datalog cache rules
- [content-addressed-workspace-store.md](content-addressed-workspace-store.md): the machine-wide content store
- [transducer-design.md](transducer-design.md): the tape transducer language used by tests and benchmarks
- [sql-executor.md](sql-executor.md): SQL sessions over facts, rule lowering, wave execution, and extension queries
- [merge-assist-v1-build.md](merge-assist-v1-build.md): Merge Assist (experimental, off by default), which detects
  in-flight conflicts, where this checkout's work overlaps other branches and open pull requests, and tells the person
  and their coding agent before they merge
- [windows.md](windows.md): the rules Rerail keeps on Windows, the defect behind each, and the module or check that
  holds it
- [blade-parser.md](blade-parser.md): the Blade parser, a Rust port of Forte, what is ported and how it is checked
- [repository-packs.md](repository-packs.md): the rule packs a repository enables, declared in its
  `.rerail/rerail.json` (or the earlier `.rerail/packs.json`), so every machine runs the same rules for the same commit,
  and `rerail config check` and `rerail config migrate`
