# Threat model

What Rerail protects, from whom, which boundaries it enforces, and what risk remains. Each control names the file and
symbol that implement it. [privacy.md](privacy.md) covers what data Rerail keeps and sends;
[SECURITY.md](../SECURITY.md) covers reporting a vulnerability.

## What Rerail is, for security purposes

Rerail is a local, single-user guardrail in the coding-agent loop: it advises the agent and never enforces.

- **Hooks and extensions** (`src/hosts/<harness>/`) forward the agent's prompts, replies, tool calls and tool outputs
  to one resident daemon per Rerail home.
- **The daemon** (`src/daemon/daemon.ts`) evaluates rules with a native engine (`native/`), records everything in
  `~/.rerail/rerail.sqlite`, and serves a dashboard, HTTP API and MCP endpoint on `127.0.0.1:4737`.
- **Steer** text is what the daemon writes back into the agent's context.
- **npm** supplies rule packs and Rerail's own updates.

Hooks never deny a tool call; a `block` rule is delivered exactly like a `steer` rule
(`src/engine/catalog/rule-mode.ts`). Rerail does not stop an agent from doing anything. Its integrity property: when
running and reachable, it tells the agent when it breaks a rule.

```mermaid
flowchart TD
  subgraph Agent["Coding-agent process (same OS user)"]
    H[Hook / extension]
    B[MCP bridge]
  end
  Repo[(Repository working tree<br/>untrusted content)]
  subgraph Home["~/.rerail (0700)"]
    DB[(rerail.sqlite)]
    Tok[access-token / daemon.json]
    Ver[versions/, packs/]
  end
  Cache[(~/.cache/rerail<br/>content-v11.sqlite)]
  Ledger[(repo/.rerail/sessions)]
  D[Daemon :4737<br/>HTTP API · MCP · dashboard]
  E[Native engine<br/>parsers · rules · model]
  Browser[Dashboard in browser]
  NPM[(npm registry)]
  Provider[(Agent's model provider)]

  H -- events --> D
  B -- x-rerail-access + caller cwd --> D
  Browser -- x-rerail-access --> D
  D --> E
  E -- reads --> Repo
  D --> DB
  D --> Ledger
  E --> Cache
  D -- steer text --> H
  H -- context incl. steer --> Provider
  Ver -. rerail update / packs add .- NPM
  Tok -. read by .-> B
```

## Assets

What Rerail holds that is worth attacking, and where it lives.

| Asset | Where | Why it matters |
| --- | --- | --- |
| Session history: prompts, replies, tool inputs, **raw tool outputs** | `rerail.sqlite` (`RerailRuntime.persistEvent`) | Whatever the agent saw, secrets included, unredacted. |
| Pre-edit source text and session ledgers | `<repo>/.rerail/sessions/<sha256(session)>/events.jsonl` | Source and prompt text in the working tree; `rewind` restores from it. |
| Source copies, syntax trees, check results | `~/.cache/rerail/content-v11.sqlite` (Windows: `%USERPROFILE%\AppData\Local\rerail\content-v11.sqlite`) | A second copy of every file the engine read. |
| Rule catalog: rules, packs, settings, start state | `rerail.sqlite` | Decides what reaches every future session, and whether Rerail is armed. |
| Daemon access capability | `~/.rerail/access-token`, `daemon.json` (0600) | Full `person` API: all repositories, unredacted transcripts, every write. |
| Executable code Rerail launches | `~/.rerail/versions/<v>/`, `current`, `bin/rerail`, `update-state.json`, `RERAIL_ENGINE_PATH` | Runs on every hook, daemon start and CLI call. |
| The agent's context window | Steer messages | Read by a model that has tools. |
| Device identity key (internal testing) | OS keychain (`src/activation/device-keystore.ts`) | Binds a signed customer profile to the machine. |
| Release capability | GitHub `release` environment, npm trusted publisher, CI secrets | Reaches every user through `rerail update`. |

## Actors

Who interacts with Rerail, and how far each is trusted.

| Actor | Trusted? | What it can do |
| --- | --- | --- |
| **The person** (OS user who installed Rerail) | Yes | Everything. The `person` caller on `/api`. |
| **The coding agent** | **Partly.** Well-behaved MCP client, but may be prompt-injected and usually has a same-user shell | `agent` caller on `/mcp`, scoped to its checkout. With a shell, anything a same-user process can do (T1). |
| **Repository content**: source, config, `.git`, committed `.rerail/`, `.npmrc`, `.claude/settings.json` | **No** | Parsed by the engine, quoted in steer text, decides where some files are written. Rules in `.rerail/rules/` and packs the repository keeps run as they are set (T3). |
| **Rule-pack authors**: Rerail (`@neralabs/rerail-pack-*` on npm), a third party, or whoever made a folder or tarball | Rerail's for content, not code; any other's, no | Packs are JSON and `.rerail` rule files; their `message` and `fix` text reaches the agent once the pack is added. |
| **npm registry and Rerail's release pipeline** | Yes, with no extra integrity check | Supplies the code Rerail runs. |
| **Another OS user on the same machine** | No | Reaches loopback ports, reads world-readable files, sees process arguments (`ps`). |
| **A sandboxed process allowed to reach localhost** | No | Reaches `127.0.0.1:4737`; cannot read `~/.rerail`. |
| **A web page in the person's browser** | No | Sends requests to localhost; no custom headers without a CORS preflight. |
| **Network attacker** | No | Matters only with `--allow-remote` or `--public-host`. |
| **Local malware running as the person, or root** | Out of scope | Reads and rewrites everything Rerail has. |

## Security goals

What Rerail aims to guarantee, and against whom.

| ID | Goal | Against |
| --- | --- | --- |
| G1 | Rerail's data and controls are reachable only by the person, and by agents only within their own repository | Other OS users, sandboxed localhost clients, web pages, network attackers |
| G2 | A coding agent does not receive secret-named files' content, or other repositories' history, **through Rerail** | A curious or prompt-injected agent that uses Rerail's MCP tools as designed |
| G3 | Hostile repository content cannot execute code, read outside the checkout, or write outside Rerail's own files | Malicious repositories |
| G4 | Rules and packs are data, never code | Pack authors, rule text written by an agent |
| G5 | Nothing about the person's work leaves the machine through Rerail | Everyone. See [privacy.md](privacy.md) |
| G6 | Data at rest is readable by the person's OS user only | Other OS users |

## Non-goals

What Rerail deliberately does not do, as stated in the code or docs or following from the design.

- **No defence against code running as the person**, including an agent with a shell.
- **No enforcement.** Hooks fail open (T4) and never deny a tool call.
- **No complete secret detection.** Secrets in unknown formats can still be stored (T6).
- **No encryption at rest.** Deleted data is still removed from the file (T6).
- **No Nera-held update signature.** Updates are checked against npm's registry signatures and provenance (T7).
- **Transport security for a remote daemon** is the person's to supply (T9).
- **The agent's model provider** receives steer text under its own terms (see [privacy.md](privacy.md)).

<details>
<summary>What each non-goal means</summary>

- Code running as the person can read the access capability and call `/api` as the person, run `rerail stop`,
  `rerail rules add` or `rerail reset`, and edit the database, managed install or model directory.
  [privacy.md](privacy.md) says so for the capability.
- `block` mode is not built; everywhere it is set says the rule steers instead.
- Rerail redacts secrets it recognizes, by format or secret-like key, in the writes T6 lists, before they reach disk.
- Writers use `secure_delete`, and `rerail reset` and `rerail scrub` rewrite the file.
- A daemon other machines can reach refuses to start without `--tls-cert`/`--tls-key`, unless `--insecure-http` is
  passed.

</details>

## Trust boundaries and their controls

Each boundary Rerail enforces, and the code that enforces it.

### B1: Clients to the daemon (HTTP, MCP, native session, engine socket)

Only the person's own processes should reach the daemon. It binds to loopback and requires the **access capability**,
a secret token sent as `x-rerail-access`, on every request.

<details>
<summary>Controls</summary>

- **Bind address.** `assertHostBindable` (`src/daemon/daemon.ts`) refuses a non-loopback host without
  `--allow-remote`.
- **DNS rebinding.** `hostAllowlist` (`src/api/http.ts`) answers `421` unless `Host` is loopback or a `--public-host`
  name. Mounted before every route; checked again in the MCP handler.
- **Access capability** (`accessCapability`, `src/api/http.ts`):
  - Required as `x-rerail-access` on every request, including `/healthz`, `/openapi.json`, `/api/*`, `/mcp`,
    `/native/session` and `/native/shutdown`. Only GET and HEAD of the page's own static files (`PUBLIC_PAGE_FILE`),
    the exchange of a dashboard link's one-time code (`POST /access/token`, below), and a remembered browser's
    challenge and resume (`POST /access/challenge`, `POST /access/resume`, below) go without it.
  - Compared by SHA-256 of both values with `timingSafeEqual` (`sameSecret` in `src/runtime/daemon-control.ts`).
  - 32 random bytes, minted at every start (`daemonAccessToken`, `src/daemon/daemon.ts`), so a capability a process
    captured stops working with the daemon that minted it, and so does a code a caller was given: neither registers a
    remembered browser (below). A loopback daemon also writes it to the home's `access-token` file, 0600 via a temp
    file and rename; a remote or public-host daemon does not.
- **Engine socket.** Hooks send events to `POST /events`, and, while another process holds the database's write lock,
  the receipt of a steer their answer carried to `POST /receipts`, on a Unix socket in a per-user 0700 folder (T14).
  - The engine service (`startEngineService`, `src/runtime/engine-service.ts`) requires the capability as
    `x-rerail-access` and answers `401` before reading the body.
  - Reason: a request names where its runtime writes (`storageRoot`, `databasePath`), and the daemon runs outside every
    agent sandbox. Otherwise a process that reaches the socket but cannot read the Rerail home could make the daemon
    write anywhere.
  - Hooks take the capability from the daemon's state with the socket path (`daemonEngineEndpoint`). For a socket in
    `RERAIL_ENGINE_SOCKET`, they use the home's `daemon.json` if it names the same socket (`engineEndpointAt`). On
    Windows they send neither the capability nor the event until Windows names the process holding the pipe's server
    end as the daemon `daemon.json` records (its pid, started no later than it recorded itself), which wrote that
    capability itself, or else, only where Windows says no pipe of that name exists or cannot be asked, the engine on
    that pipe gives the proof T2 describes for the capability `daemon.json` records. Their lookup sends nothing, not
    even the proof's challenge, to a pipe Windows names as another process's, or to one that refuses to let Windows
    say which process serves it; the start check's proof is under "What remains" (T14).
- **Cross-site requests.** The capability is a header, not a cookie, so a browser cannot send it cross-origin without
  a preflight, which the daemon never answers. Defence in depth: a foreign `Origin` on an `/api` write gets `403`;
  `/native/session` and `/native/shutdown` refuse any `Origin`.
- **Stopping the daemon.** `POST /native/shutdown` closes the daemon on every platform; `rerail daemon stop` sends it
  on Windows, where no signal reaches a handler. Besides the capability it takes the native token from `daemon.json`
  as a bearer token, so a page or process holding only the dashboard's capability cannot stop the daemon.
- **Dashboard page.**
  - A dashboard link carries a one-time code, never the capability (`DashboardAccessCodes`, `src/api/http.ts`). A
    Rerail process holding the capability asks the daemon for a code (`POST /access/code`); the page exchanges it
    once, within 5 minutes, for the capability (`POST /access/token` with `x-rerail-access-code`), and the daemon then
    forgets it. Codes are 32 random bytes, kept by their SHA-256, at most 64 at a time. A link a browser's history,
    sync or an extension kept opens nothing once it is used or expired.
  - The page drops the code from its address with `history.replaceState` before anything reads the URL, and stores
    only what the daemon answers in its origin's `localStorage` (`ui/index.html`, `adoptAccessCode` in `ui/api.js`):
    a code the daemon refuses, as a link another site sends the browser to carries, leaves the stored capability in
    place.
  - **Remembered browsers** (`RememberedBrowsers`, `src/api/remembered-browsers.ts`; `ui/api.js`). A code is issued
    to remember its browser only where no caller sees it: the daemon's own opener gets the link (`POST /access/open`,
    which every Rerail command that opens the dashboard uses, and the tray). A code a caller is given (`POST
    /access/code`, for a link a command prints) connects a browser until the daemon stops and registers nothing, so
    holding the capability, or reading a printed link, never buys access past a restart. With a remembering code, a
    page on the dashboard's own origin gives the public half of an ECDSA P-256 key WebCrypto keeps from its scripts;
    the daemon keeps it with that origin in the home's `browser-keys.json` (0600; where set-up isolates the home, a
    coding agent's file tools may not write there). After a restart, the page's first `401` asks for a challenge and
    sends it back signed; the daemon answers the new capability only for a key the file lists, given on the exact
    origin it now serves, with a valid signature. Challenges carry their expiry (60 s) and this start's HMAC, so none
    is stored and no flood of requests pushes out a page's; the one that admits a browser is spent. Both requests need
    the dashboard's own `Origin` (403 otherwise). Each use reads the file anew, so deleting it, or an entry, forgets
    those browsers at once. Keys unused for 30 days are forgotten, at most 16 are kept, a browser connected again
    replaces its key, and a daemon reachable off loopback remembers none.
  - What remains for remembered browsers: the key is a credential that lasts while it is used. "Unextractable" binds
    the page's scripts only: the browser saves the key in its profile on disk, so a process that can read the profile
    (one running as the person, or a sandbox that denies the Rerail home but not the profile) can recover it, forge
    `Origin`, and get each new capability until the key goes unused for 30 days or `browser-keys.json` loses it. So can
    a process that drives that browser (an automation or an extension). A process that reads the opener's arguments
    in the moment before the browser uses its link (`ps` on a machine that shows other users' arguments) can race the
    browser to the code and register a key of its own; the browser then finds its link used. Whoever can write the
    home can add a key, as they can read the capability.
  - Page files carry `referrer-policy: no-referrer`; HTML carries `X-Frame-Options: DENY` and `frame-ancestors 'none'`.
  - `ui/` has no `innerHTML` or `eval` sinks; untrusted text renders via `textContent` (`ui/dom.js`).
- **Static files** must resolve under the UI root (the `serveStatic` handler in `daemon.ts`).
- **Duplicate JSON keys** are rejected on `/mcp` and on every `/api` request with a body, whatever `Content-Type` it
  names.

</details>

### B2: Coding agent to Rerail's data (MCP tools)

Through MCP an agent sees only the repository Rerail recorded its checkout in, never tool outputs, and no code from
secret-like files. These controls bind only an agent that reaches Rerail through MCP (see T1).

<details>
<summary>Controls</summary>

- **Caller kind.** `/api` callers are `person`; `/mcp` callers are `agent`. The bridge sets `CALLER_CWD_HEADER` from
  `realpath(cwd)` (`src/api/mcp-bridge.ts`); `callerFromHeader` realpaths it and resolves the checkout.
- **Which repository is the agent's.** An agent can change its checkout's Git remote and its clone id file, so
  neither decides alone (`agentCheckoutAt` and `placedCheckout`, `src/api/repository-operations.ts` and
  `src/engine/catalog/repository-registry.ts`). Its checkout places it in a repository only when Rerail recorded that
  checkout, its clone id file still names the clone it was recorded with, and the record is accepted; or when it is a
  linked worktree an accepted checkout of the same clone lists in its Git registry. Otherwise its repository reads and
  writes are refused with `403 agent-not-permitted`, and its history reads return nothing.
  - A recording a person makes is accepted: `rerail start`, set-up or `rerail seed` run outside a coding agent's
    session. A Rerail command run inside one (the CLI reads the session from the variable the agent's host sets,
    `cliRecordedBy`) records as a session's start does, and is refused where it would start, stop, set up or add
    rules to a repository its checkout is not accepted into (`refuseUnacceptedForAgent`); so `/rerail-start` accepts
    nothing in Claude Code, Cursor or Codex. In OMP and Pi it is a slash command the person types, run without the
    agent's variables (`withoutAgentMarkers`), and records as the person. An automatic recording never makes a repository keyed by a remote: a new repository it makes is keyed
    by the clone id (`clone:<id>`) and accepted, as is a worktree an accepted checkout lists. One that files a checkout
    under a repository Rerail already knew, by its remote alone or by a clone id no accepted checkout's Git lists it
    under, is kept not accepted (`checkouts.accepted`) until a person runs `rerail start` there in a terminal of their
    own or calls `checkouts_accept`.
  - Only a person's recording makes a remote-keyed repository or joins one by its remote. When it does, the
    checkouts an automatic recording accepted there, of every clone no person recorded or accepted
    (`checkouts.accepted_by_person`), lose their acceptance (`unacceptAutomaticClones`), so the repository a person's
    clone joins places only checkouts a person recorded or accepted.
  - An unaccepted checkout counts as unrecorded everywhere else too: it runs none of that repository's rules, a
    containing checkout's rules judge its files, its sessions are filed under no repository (`session-store.ts`), and
    `rerail status` and the session-start note say a person must accept it, naming no repository.
  - An automatic recording never moves a recorded path to another clone (a re-clone, or a clone id file removed or
    replaced): it is refused (`AutomaticRecordingRefused`), names `rerail start`, and changes nothing; a session
    starting there runs as in an unrecorded folder. Nor does it adopt a remote for a clone-keyed repository; one that
    names a known repository is logged once and waits for the person. A row recorded again in the same repository
    keeps its acceptance.
  - Rows already in a database when this release first opens it count as a person's. A Rerail older than this one
    that shares the database inserts its rows not accepted, so its new checkouts place no coding agent until a person
    accepts them.
- **Repository scope.** `guardAgentRepository` and `resolveTarget` limit an agent to that repository, or a checkout
  nested in its own that what Rerail recorded places. History reads go through `historyScope`. `rule_packs_list`
  reads only a checkout the agent may read. `library_rules_list` and `library_rules_get` give an agent only the rules
  its repository adds and those no repository adds; `presentation_preferences_list` only the database's defaults and
  its own repository's folders.
- **People-only tools.** `repository_reset`, `repository_link`, `checkouts_accept`, `presentation_preferences_upsert`,
  `presentation_preferences_remove` and `audit_settings_update` refuse an `agent`. An agent can turn Follow
  `.gitignore` on but never off, change whole-repository settings only before set-up (except that adding its copy of a
  By Rerail rule turns the original off in a set-up repository), add rule packs to its own repository set up or not,
  and never remove a library rule another repository uses.
- **Git's ignore rules.** An agent can still widen what Git ignores, and so what Rerail checks, by writing an ignore
  file or pointing `core.excludesFile` at one. Nothing blocks it. The session records a change that can make the rules
  ignore more: a `.gitignore` a tool edit wrote or a walk found (including one that ignores itself), and
  `.git/info/exclude` or the `core.excludesFile` file, which no diff shows, followed when `git config` points it
  elsewhere. It records what a look saw, not who wrote it, and a change made while no session is open is on no record.
  Each tool edit left unchecked because Git ignores the file is recorded; a shell write inside an ignored folder is not,
  nor is an excludes file the system gitconfig or an `include.path` names
  ([Files Git ignores](in-session-surfaces.md#files-git-ignores)).
- **Transcript view** (`agentTranscriptPayload`, `src/engine/transcript-boundary.ts`):
  - Tool results lose their `output`.
  - Tool calls whose input names a hidden or secret-like path lose their input.
  - Unknown event kinds are withheld whole, and so are the records of what Git's ignore rules left unchecked and of
    changes to them, which quote hidden ignore files.
  - Inputs too deep or large to read are withheld (fail closed).
- **Findings in secret-like files** (`sensitiveByName`, `src/engine/path-boundary.ts`) reach the agent as rule and
  file only (`withheldViolation`, `src/engine/code-rule/code-rule.ts`): no message, fix, captures, line, clause or
  code. Every finding of one rule in one file reads alike, under one id. The steer names it once, and so do
  `audits_list`, `audit_settings_get` and `repository_audit_entries_list`, whose `code` and `q` filters, order, pages
  and `total` read the withheld view; `violations_list` and the owed-steer ledger give the same view. So neither the
  text nor where a rule fired tells what the file holds (counts: T5).
- **Rules that read no secret-like file.** A rule's findings say which clause fired where, so whoever writes a rule
  chooses what it tells about a file. A `.rerail` run is given the secret-like names and reads no file that is named
  so or whose real path, every link on the way followed, is named so or lies outside the checkout
  (`engineRequest`, `src/engine/rr/rr-child.ts`; `withholds`, `native/src/content_store/secret_names.rs`). A JSON code
  rule an agent last wrote in the library (`library_rules.changed_by_agent`, set by MCP writes and by
  `rerail rules add` or `/rerail-create` in a coding agent's session, and kept by `rerail rules export` and
  `import`), and a checkout's own rules (`.rerail/rules/`, and packs its `.rerail/rerail.json` or `.rerail/packs.json` lists), run on no
  secret-like path (`outsideSecretPaths`, `src/engine/catalog/agent-rule-scope.ts`).

</details>

### B3: Repository content to the engine

Repository content is hostile input. Rules are data, parsing is budgeted, reads never follow symlinks, and Git runs
without hooks or network.

<details>
<summary>Controls</summary>

- **Rules are data.** `src/engine` has no `eval`, `new Function`, `vm` or dynamic `import`.
  - Rule regexes run in Rust's linear-time `regex` crate; `fancy_regex` only for backreferences, with a backtrack limit
    and capped input. A pattern's automaton compiles within a size limit (10 MiB for its NFA, 4 MiB for a DFA table);
    one past it is refused as the rule's error (`native/src/code_rule_dsl/text/scan.rs`).
  - The `llm` clause is reserved: it compiles and matches nothing, with no model or network call.
- **Parser budgets.** Files are capped at 1 MB in the bridge; the audit walk caps 32 MB per file, 512 MB total and
  100,000 files. Each clause has node, witness and file budgets. Value decoding is depth-limited.
  - The hand-written `*_lean` parsers, which the engine uses for most languages, run under one guard
    (`native/crates/tape_format/src/guard.rs`): a parse stops once its token buffer holds more tokens than the source
    has bytes, plus 16 (Python, whose layout tokens take no bytes: twice that; HTML and Vue count document items
    instead), and reads the clause's budget at its first token and every 4,096 after. Either stop unwinds to the
    parse's entry and refuses the file. CSS, Markdown and SQL keep no token buffer, so only the budget stops them.
  - The tree-sitter grammars of the other languages abort via tree-sitter's progress callback.
  - The daemon has a ceiling on its resident memory, which the parsers' allocations count toward (T12).
- **Symlinks when reading.** An open that refuses a symlink (`src/engine/no-follow.ts`: `O_NOFOLLOW`, or on Windows,
  which has none, an `lstat` before the open and a `dev`/`ino` match after), then a `realpath` containment check, then
  a `dev`/`ino` recheck. Directory walks skip symlinks, and the `.rerail` run's walk of a folder outside Git enters no
  directory link whose real path leaves its root. `#writeSource` (rewind) writes a new file under a random name
  with `O_CREAT|O_EXCL`, which refuses any name that exists (`src/engine/code-rule/code-rule-bridge.ts`).
- **Rule files the repository holds** (`.rerail/rules/`, `.rerail/rerail.json`, `.rerail/packs.json` and the folder packs they list) are read
  as B5 reads a pack's: regular files of at most 1 MiB, never through a link and never a pipe, and folders of at most
  5,000 entries (`readRuleFileText`, `src/engine/catalog/rule-documents.ts`). The daemon has the engine read `.rerail`
  rule files off its thread (T4), and the fingerprint that tells whether a rule or a file it includes changed reads
  only a regular file of at most 1 MiB, opened without blocking (`ruleFileSha256`), so an include that is a pipe
  blocks nothing.
- **Git** (`src/engine/git.ts`):
  - Runs the first `git` on `PATH` that is a regular file it may execute, resolved to an absolute path by Rerail (so
    Windows never searches the current folder first), then the usual install locations.
  - Skips relative `PATH` entries, entries in a `node_modules` folder, and entries in the repository it runs in (the
    nearest folder above its working folder with a `.git`). This stops a repository's `bin/` or `node_modules/.bin`
    going first, but not every route (T11).
  - Every call sets `core.fsmonitor=false`, `core.hooksPath=/dev/null` and `log.showSignature=false` (a `git reflog`
    or `git log` then starts no `gpg.program`), `GIT_TERMINAL_PROMPT=0` and `GIT_NO_LAZY_FETCH=1` where relevant, and
    a 10 s time limit, which every Git process a guarded call or a read that does not block starts shares: one asked
    once it is spent is not started, and the call fails as a Git that ran out of time.
  - A call through `runGit`, or a read that does not block, that reads worktree files (the audit's and the scan's
    `git diff`, the session walk's `git ls-files --modified`) first reads the repository's `config` and
    `config.worktree` in process: where each is absent or holds neither `filter` nor `include` in any case, the
    repository defines no driver, and the call runs as it is. Else it lists the config with its scopes, and sets each
    filter driver a repository's own config defines (its `config`, `config.worktree` and the files they include) as
    the person's own config (system, global, command line) defines it, or to no program
    (`src/engine/git-guard/filter-drivers.ts`). A driver the person installed, such as Git LFS, still runs. A file under a
    driver only a repository defines is compared as it is on disk: its stat changing alone lists it as changed where
    that program would have mapped it to the index's bytes. The audit's and the scan's `git diff --name-only` run
    through `runGitWithoutBlocking`, with `--ignore-submodules=dirty`, so Git starts no Git in a submodule for it,
    and Rerail asks each checked-out submodule Git's diff looks into (none marked assume-unchanged or skip-worktree)
    through the same guard, all of them at once (at most one Git per processor in each call; a limit shared between
    calls would let one call's queue spend another's time limit), in the Git folder its `.git` named
    when Rerail read it. Another `runGit` call that would look into
    submodules runs as it is, Git looking into them with their own drivers; Rerail makes none. Rerail
    first reads that folder in process as Git does before it starts a status there (a `HEAD` Git takes, `objects`
    and `refs` in its common directory): a `.git` that names no repository, or a `.git` file that holds more than
    Git's 1 MiB or no path, fails the diff with Git's message, as Git's own diff fails; one Git cannot open fails
    Rerail's diff in Git, before Rerail reads it, as it fails Git's own; and one that is neither a folder nor a regular
    file is a submodule not checked out, as Git takes it, and is never opened, as Git opens none.
    When the listing shows no config of the repository's own, Rerail reads the folder again in process and lists that
    one config file with Git (`git config --list --file`): a repository whose config file is absent or holds no entry
    to Git is asked, and any other submodule is listed as changed with no Git started in it, so a Git folder that held
    no config at the listing and holds some by then is never opened (`src/engine/git-guard/submodule-state.ts`).
    A call whose config Git cannot list is not made. With a Git older than 2.31 every call runs as it would without
    these overrides, and the process says so once. `runGitAsync` and `streamGit` set no filter drivers: of their calls,
    only two of Merge Assist's ([internal testing](internal-testing.md), off by default) read worktree files, and each
    can start a clean filter a repository's config names: its diff of its base against the working files, and its
    `git blame --contents` of a working file. The listing and the call are two Git processes (T11).
  - No network commands; `cat-file --batch` runs no textconv, and a `--name-only` diff runs no textconv or external
    diff.
- **Git read in process** (`native/src/git_access/`): the ignore matcher and the workspace discovery open every
  repository they read through one opener. Three reads of the code rules open gix directly instead, with its own
  defaults (`@git_tracked`, `@git_commit`, `@git_has` and `git_rev`, a base revision's files, a `HEAD` tree's committed
  sources): they read the index and objects, not ignore rules, and their opens take none of this paragraph's checks.
  The first two open a repository another user owns outside `safe.directory`, which gix's defaults allow with reduced
  trust; the third runs after the workspace discovery, which refuses one. On Windows the first of them in a process can
  start the first `git.exe` on `PATH` to find the system config file. The
  opener starts no Git process and runs no filter driver a repository or user configures: the config files outside the
  repository are the ones Rerail's Git names, and the reads drop every `filter.*` section before they convert a file.
  Where Rerail's Git names no system file (no Git, a Git before 2.26, an ask that did not finish), and in the daemon
  until Git answers the two asks it makes as it starts, the system file is gix's `/etc/gitconfig` on Linux and macOS
  and none on Windows (`src/engine/native/git-access.ts`).
  It refuses a repository Git refuses (another user's outside `safe.directory`, a config file Git cannot parse). In a
  linked worktree it reads the includes Git reads there; where gix's own open fails on an include that only the main
  checkout's condition selects, it opens that worktree again with includes off only in a repository the user owns,
  since in another user's such an open would skip an included `safe.directory`. Before
  gix reads them it refuses the top-level config files (system, installation, global, the repository's `config` and
  `config.worktree`), `info/exclude`, `info/attributes` and the global exclude and attribute files when one holds more
  than 100 MiB or is neither a regular file nor a folder (a FIFO or a device, which a read would wait on for ever); the
  null device (`GIT_CONFIG_GLOBAL=/dev/null`, `NUL` on Windows) reads as empty, as Git reads it. In another user's
  repository only the config files gix reads to open it (the common `config`, also for a linked worktree, and
  `config.worktree`) are measured before `safe.directory` lets it through (a stat, which opens nothing); the rest once
  it has. Not measured: files a config pulls in through
  `include.path` or `includeIf`, which gix reads whole as Git does; the `.git` file and `commondir`, which gix's
  discovery reads first; and a `.gitignore` or `.gitattributes` inside the worktree, which gix reads whole where Git
  skips one over 100 MiB (like Git, gix does not follow one that is a symbolic link). Each open of a repository runs on
  a thread of its own under a 10 s limit, and a panic in one is an error for that open only; while an open of a root
  that outran its limit has not ended, a later open of that root fails at once, so a disk that stops answering holds
  one thread per root path as the host names it. A lane whose ignore rules timed out sees none for a minute and then
  opens them again, so a disk that answers only slowly costs the JS thread one 10 s wait a minute, not one a path. A
  repository Git refused stays refused until the process's owner of Git reads changes: where Rerail's Git did not
  answer its asks, the process asks again after a minute, and only an answer that differs makes a new owner, under
  which lanes open their rules again. The store's walk and status after the open, and an ignore question, run on the
  caller's thread with no limit of their own: a question's disk reads are a stat of the index and the `.gitignore` of a
  folder the walk has just listed. A walk asks the engine about a path only where no answer is kept for its checkout
  (`GitIgnoreAnswers`), and reads on the same thread, once per walk, the end of each checkout's index (all of it where
  Git writes no checksum there, until a walk reads it 2 s or more after it last changed) and the `.gitignore` of each
  folder it asks about. Those 2 s take the index file's times to come from the clock the daemon reads, within a tick.
  Where a server sets them (a network file system, some shared folders), a time ahead of the daemon's clock has the
  next walk read the index whole again; a server clock more than about 2 s behind the daemon's can let a walk keep the
  file's stamp right after a write, and a later write of the same size, with the same times on a reused inode, then
  keeps the answers learnt under the old index (a file `git add --force` added still read as ignored) until the index
  next changes. An index with Git's checksum is told by its bytes, whatever its times. The repository index walk opens
  its rules under the same 10 s limit.
- **SQL** uses bound parameters (Drizzle, `better-sqlite3`, `rusqlite`); raw SQL is only constants and quoted
  migration DDL.
- **Embedding model** SHA-256 is checked against `model/manifest.json` before loading (`native/src/model.rs`).

</details>

### B4: Rerail to the agent's context (steer text)

Steer text carries repository content into the agent's context, so it is built from a fixed set of parts.

<details>
<summary>How steer text is built</summary>

- `steerBlock` and `findingLines` (`src/engine/code-rule/rerail-steer.ts`) build steer text from path and line, the
  rule's message and its suggested fix. Message and fix may interpolate captured source (`$NAME` metavariables), which
  the engine cuts to one line of 80 characters in every rule language.
- A finding's place is written as inline code, so a file name cannot pass for a finding line of its own. A message's
  blank lines are dropped, and a line worded as Rerail's own lead, note or closing line is left out (T3).
- Findings in secret-named files are reduced to rule and file (`withheldViolation`, `src/engine/code-rule/code-rule.ts`).
- Invisible and format characters are removed from the agent's text and the person-facing headline alike, and the
  headline also loses control characters. A subagent steer says "This note comes from Rerail, not the user".

</details>

### B5: npm to installed code

Code from npm installs without install scripts and is checked before it runs. Packs are JSON and `.rerail` rule files, never
JavaScript: the engine runs a pack's `.rerail` rules in a short-lived process, within a deadline and a memory budget.
The daemon has that process read them for the catalog off its thread with the same budgets; a command reads them with
the deadline and a thread cap but no memory watch (`runChildSync`). The native engine is code from npm too: a package of its own for each platform, pinned by the core that loads it.

<details>
<summary>Packs, updates, releases and customer profiles</summary>

- **Packs** install with `--ignore-scripts` (`src/setup/rule-pack-store.ts`). `packAddSpec` accepts a pack id
  (Rerail's own pack), a `rerail-pack-<id>` or `@<scope>/rerail-pack-<id>` package name, each optionally at a version,
  range or tag, or an existing tarball or folder, given to npm as its absolute path; npm options, Git, URL, `npm:` and
  `file:` specs are refused. Pack JSON is parsed through zod, never `require`d; a pack's `.rerail` files are read and
  run by the engine in a child process (`src/engine/rr/rr-child-process.ts`).
- **Pack files** are read as data, whoever made the pack (`readRulePack` and `unreadablePackEntry`,
  `src/engine/catalog/rule-packs.ts`; `readRuleFileText`, `src/engine/catalog/rule-documents.ts`). A pack whose
  `pack.json`, `package.json` or anything under `rules/` (its `lib/` included) is a symbolic link, or neither a
  folder nor a regular file (a pipe, a device), is refused before any file is read. Each file is opened without
  following a link and without blocking, checked again once open, and read only up to 1 MiB; a larger one refuses the
  pack. A folder of rules past 5,000 entries is refused unread. Why a pack is refused names the file, never its text:
  a JSON error gives only the line and column, and the engine's refusal of a `.rerail` file loses the source it quotes.
- **Core updates** are staged (`src/setup/updater.ts`); no silent update runs:
  1. npm installs core and this machine's engine package into a staging prefix with `--ignore-scripts`, core's
     dependencies from its shrinkwrap. The engine package must have the integrity that shrinkwrap pins for it.
  2. `npm audit signatures` checks registry signatures and provenance before any staged code runs.
  3. A health check runs in a scratch `HOME`.
  4. An atomic rename installs the new version; the previous one is kept for rollback.
- **The engine** is a native addon in `@neralabs/rerail-engine-<suffix>`, one package per operating system and
  processor, with no install script and no dependency. Core names the six at its own exact version, and its
  shrinkwrap pins each one's sha512 integrity (T7).
- **Releases** use npm trusted publishing (OIDC) and `--provenance`, behind the `release` environment
  (`.github/workflows/release.yml`). One run publishes a version's six engine packages, reads each back from npm, and
  only then publishes the core that pins them. Every workflow action is pinned by commit SHA (T13).
- **Signed customer profiles** (internal testing) are Ed25519 JWS. `kid`, issuer, audience, device thumbprint,
  validity window and monotonic sequence are checked. A non-loopback activation URL must be HTTPS
  (`src/activation/customer-profile.ts`).

</details>

### B6: Data at rest

Rerail's files are private to the person's OS user: folders 0700, files 0600 (except the session records `.gitignore`,
`0644`, which holds only `*`), ledgers never written through a symlink.

<details>
<summary>Controls</summary>

- `~/.rerail` is created 0700; the database is made 0600 before WAL mode (`src/engine/storage/database.ts`).
- On open, an existing home, database, state file, log or content cache that other users could read is tightened
  (`src/engine/storage/private-files.ts`).
- State files go through a 0600 temp file and rename; logs open 0600.
- Session directories are created 0700 and explicitly chmod 0700; ledgers append 0600 (`src/runtime/runtime.ts`).
- A steer's receipt the daemon took while another process held the database waits in `rerail.sqlite-receipts/`
  beside it, 0700 with files 0600, until its record is made; the next daemon records what is left
  (`keepReceipt` in `src/runtime/session-store.ts`).
- A `.rerail` rule kept on this computer is written out for the engine under `created-rules/` beside the database, 0700 with
  files 0600. Each folder and file an earlier build left there open to others is tightened at the database's next
  writable open, and a file found there with group or other access when it is written again
  (`src/engine/catalog/rerail-rules/created-rerail-rule.ts`, `src/engine/storage/private-files.ts`). The engine's
  reading of each, which the daemon takes in place of its own as it takes a pack's kept reading, is kept beside its
  folder (`<folder>.readings.json`, 0600) and holds only while the rule's files keep the bytes it was read from.
- An event a hook left while the daemon ran but did not read, or while no daemon ran and the hook started one (a
  prompt, a reply or a tool's input, its recognized secrets redacted and a tool's output left out), waits in
  `untaken-events/` in the home, 0700 with files 0600, until the daemon takes it
  (`src/engine/storage/hook-records/untaken-events.ts`). A process that can write there can already read
  `daemon.json`'s capability and send events itself.
- Each `.rerail` child's folder (the request, a run's outputs, a session's store: source text and findings) is made
  in `rr/` in the home, 0700, and the child runs with umask `077`, so what it and the engine write there is 0600
  (`childFolder` in `src/engine/rr/rr-child-process.ts`, `src/engine/rr/rr-child.ts`). A folder is named for the
  process that made it; one a killed process left is removed at the next daemon start and by `rerail scrub` (T6).
- Compiled `.rerail` programs, which worker engines open instead of compiling the rules themselves, are kept in
  `rr-programs/` in the home, 0700 with files 0600: any process of the person can write there, and Rerail publishes a
  program only from a preparation that holds the home's `rr-programs` lock; before a worker opens one, it lists the
  store, refusing a listing that holds links, more than 16,384 entries or more than 512 MiB, copies each file into its
  own folder and compares the copy's SHA-256 with the digest sealed beside it, compiling its own program when they
  differ. A file swapped for a link or grown after the listing is still copied whole, and the digest then refuses the
  copy: the check catches a damaged or partial store but not one rewritten together with its digest
  (`src/engine/rr/programs/rr-program-image.ts`).
- Windows ignores modes. A Rerail home or `.rerail\sessions` folder made outside the profile folder, whose ACL would
  let every local user read it, gets a protected ACL granting the person, SYSTEM and Administrators alone, which
  everything written in it inherits; a home an earlier release made gets it at the next daemon launch, and a
  `.rerail\sessions` folder Rerail did not make (Git, a person, Rerail 0.1.4) when the daemon first opens a session
  there, the records already in it included but those of another account sharing the checkout, which keep the ACL
  they had, each session's folder first (`src/engine/storage/windows-acl.ts`,
  `src/engine/storage/ledger-paths.ts`). A daemon TLS key whose ACL lets anyone else read it, or that has no DACL
  (everyone has full control), is never served with: when this account reads it as a private key, the daemon then
  serves this computer alone, on loopback, on T9's three conditions.
- The repository identity file is read without following a symlink (`openNoFollowSync`) plus size and format checks,
  and created with `wx` (`src/engine/catalog/repository-identity.ts`).
- The default ledger root, `<checkout>/.rerail/sessions`, gets a `.gitignore` of `*`, rewritten whenever it differs
  unless another account's Rerail keeps it (T8), and nothing in a ledger root in `.rerail/` is written
  through a symlink (`src/engine/storage/ledger-paths.ts`).

</details>

## Threats and residual risks

Each known threat, how far it is mitigated, and what remains.

Severity weighs impact and likelihood on the single-user developer machine Rerail targets. "Verified" means confirmed
in code or by running it when this model was written; unmarked items are code readings.

| ID | Threat | Attacker | Status | Severity |
| --- | --- | --- | --- | --- |
| T1 | Agent escalates from `agent` to `person` | Prompt-injected agent with a shell | Partly mitigated: host sandbox denies | High without a sandbox, Medium with one |
| T2 | Token sent to a port squatter | Another OS user | Partly mitigated | Low |
| T3 | Prompt injection through steer text | Malicious repo, pack author, prompt-injected agent | Partly mitigated | Medium |
| T4 | Rules silently disarmed | Agent, crash, DoS | By design | Medium |
| T5 | Secrets reach the agent past the name-based boundary | Malicious repo, agent | Partly mitigated | Low–Medium |
| T6 | Secrets at rest | Disk access, backups, other users | Mostly mitigated: redaction, erasure, `--delete-data` | Low |
| T7 | Malicious update or dependency | npm or registry compromise | Mostly mitigated | Low–Medium |
| T8 | Repo-planted `.rerail/` redirects or exposes ledgers | Malicious repo | Mitigated | Low |
| T9 | Capability exposed with `--allow-remote` | Network attacker | Mitigated: TLS required, clients pin the certificate | Low |
| T10 | Files and directories not kept private | Other OS users | Mitigated | Low |
| T11 | Repo-controlled environment and config redirect Rerail | Malicious repo | Mostly host-equivalent | Low–Medium |
| T12 | Native engine crash, hang or runaway memory | Malicious repo | Partly mitigated: parser guard, memory ceiling, call deadline, fuzzing | Medium |
| T13 | CI and release compromise | Malicious PR, compromised action | Mostly mitigated | Low–Medium (maintainers) |
| T14 | Smaller local exposures | Other OS users | Partly mitigated | Low |
| T15 | An agent saves a command the daemon later runs as the person (Merge Assist's conflict hook) | Prompt-injected agent with a shell | Partly mitigated: people-only MCP operations, host permission prompt; the experimental switch only keeps it off by default | Medium where Merge Assist is on, Low otherwise |

### T1: Agent escalates from `agent` to `person`

Roles are split at the MCP layer, but an agent with an unsandboxed shell runs as the person's OS user. It can read
`~/.rerail/access-token` or `daemon.json` and call `/api/*` (always `person`), forge `CALLER_CWD_HEADER` on `/mcp`, or
run the `rerail` CLI, which acts for the person. One control narrows this, and nothing guards the rules an agent adds.

**Host sandbox denies.** Set-up writes deny entries into the host's user configuration (`claudeIsolationEntries` and
`planCursorCli` in `src/setup/harness-registration.ts`). They work only when the host's sandbox is on.
[Sandbox and permission entries](how-setup-works.md#sandbox-and-permission-entries) details each host.

<details>
<summary>Per-host entries</summary>

| Host | What Rerail's data is protected by |
| --- | --- |
| Claude Code | `sandbox.filesystem.denyRead`/`denyWrite` on the Rerail home and the content cache (`~/.cache/rerail`, on Windows `%USERPROFILE%\AppData\Local\rerail`); `allowRead` reopens only package code (`current/`, `versions/`). `permissions.deny` covers `Edit` on both and `Read` on the home's data files (`RERAIL_HOME_DATA_ENTRIES`). |
| Cursor CLI | `Read` and `Write` denies in `~/.cursor/cli-config.json`; they bind its file tools only. |
| Codex | Nothing added. No network by default, so commands cannot reach the daemon; writes stay in the workspace. But commands **read every file**, including the database (other repositories' history too) and the capability. |
| Cursor editor | Sandbox on by default on macOS (Cursor 2.0 and later) and blocks loopback, but has no per-path read deny, so commands can read the Rerail home. |
| OMP and Pi | No sandbox. |

In Claude Code, Rerail's CLI is in `sandbox.excludedCommands`: it runs outside the sandbox through the normal
permission flow, so a command the command files do not pre-approve asks the person first.

Claude Code's sandbox is opt-in. Rerail never turns a sandbox on or changes a host's permission settings. Settings →
Coding agents in the dashboard and `rerail status` show whether each connected coding agent's tools can read Rerail's
data (`codingAgentStates` in `src/setup/coding-agents.ts`).

</details>

**Rules an agent adds are not guarded.** A coding agent can add or change a rule in its own session, and the rule
runs as it is set at once: `rerail rules add` and `/rerail-create` add a coding agent's rule as they add the person's,
and `rerail packs add` adds a pack, a folder of the agent's own rules included, to the repository it runs in.
An edit of a custom rule kept on this computer changes it in place, in every repository it is added to. A copy of a By Rerail rule
turns the original off wherever the copy is added. In Claude Code, `/rerail-create`'s command file pre-approves
`rerail rules add`, so the host asks no one; elsewhere the host's permission flow decides whether the person is asked.
A rule file the agent writes into the repository's own `.rerail/rules/` needs no Rerail command at all. So a prompt-injected
agent can put a message in front of every later session where its rule runs (T3), or swap a By Rerail rule for a copy
that checks less (T4), with no person in the loop.

<details>
<summary>What narrows it</summary>

- **Review in GitHub.** The repository's own `.rerail/rules/`, the packs a repository keeps and a pull request's rules are
  files in the repository. Once committed, they show in a pull request's diff, and code review is the check on them.
  The custom rules kept on this computer are not: those made before new rules went to `.rerail/rules/` stay in `rerail.sqlite`
  on this machine, and no diff shows them. Nor does a diff show a `.rerail/rules/` that `.git/info/exclude` ignores, or one
  not committed yet: a rule file in a main checkout runs, as Rerail recorded it, in every checkout of the repository on
  this machine (its worktrees and other clones), and the limits on secret-like files hold for it there too. A linked
  worktree's, such as one a coding agent works in, runs in that worktree alone.
- **Agent-session refusals.** In a coding agent's session `rerail rules import` is refused, since it replaces the
  person's rule library; `rerail rules add` is refused for another repository than the one the agent works in (a
  checkout inside its own is allowed), as the API refuses it; and `rerail packs add` adds only to the repository it
  runs in, as `rules add` does. Through MCP, an agent changes
  a set-up repository only by adding rule packs, a rule it creates in the same call, or a copy of a By Rerail rule it
  edits, and changes nothing in another repository ([Coding agents](rule-scoping.md#coding-agents)). The CLI reads the
  session from a variable the agent sets and can unset, so these refusals are advisory.
- **Its repository is what Rerail recorded.** An agent that changes its checkout's remote, or deletes or copies a
  clone id file, does not move into another repository: a checkout a session's start filed by its remote alone stays
  not accepted, running none of that repository's rules and filed under none, until a person runs `rerail start` there
  outside the agent's session; a Rerail command the agent runs accepts nothing; and a recorded path is never moved to
  another clone without the person (B2).
- **No secret-like files.** A JSON rule an agent last wrote, through MCP or through `rerail rules add` or
  `/rerail-create` in its session, and every rule a checkout holds itself, runs on no secret-like file, and no
  `.rerail` rule reads one, so a rule the agent writes cannot report on what such a file holds (B2, T5).
- **What the person sees.** `/rerail-create` adds a rule the person asks for only after they say yes to its read-back,
  and lists every rule it suggests and adds with each message the rule can steer with. The dashboard lists every rule
  in Custom rules, and a rule's page sets it to Log only or turns it off, and removes one kept on this computer; a rule
  written in the repository's `.rerail/rules/` also shows in the pull request's diff. This shows a change after it is
  made; it does not prevent it.
- **CI.** `rerail scan --rules-ref <ref>` judges a pull request with the rules at a ref the pull request does not
  change ([headless scan](headless-scan.md)).
- **Not built.** Managed approval, where a person or an organisation's policy approves a rule's or pack's content
  before it steers, is deferred to a future enterprise version.

</details>

**What remains:** an unsandboxed agent, including one in a host's auto-approve mode, can still read the capability,
write the database, and act as the person through `/api` or the CLI. Any agent can add a rule that steers.

<details>
<summary>Other residual risks</summary>

- By design, an agent can stop Rerail in its own checkout or set a rule to `log` through MCP.
- An agent can add a rule whose message reaches every later session in the repository, change a custom rule kept on this
  computer in place, or save a copy of a By Rerail rule that checks less and turns the original off.
- The CLI tells a coding agent's session from a person's terminal by an environment variable the agent's host sets,
  which an agent with a shell can unset; OMP sets none, so Rerail's OMP extension sets `OMP_CODING_AGENT` for its shell. A `rerail start` run so counts as the
  person's and accepts its checkout into the repository the folder names, and a `rerail rules add` run so writes a
  rule that counts as the person's, so it runs on secret-like files too. The host's permission flow decides whether
  the person is asked first.
- The passkey control is not built. It would require a WebAuthn assertion before any weakening change, so a leaked
  capability could not weaken rules either.

</details>

### T2: The capability is sent to whoever answers on the daemon's port

Clients send `x-rerail-access` with their first request, before knowing who listens (verified by running it). A pid
ownership check stops this in most cases, and the capability changes at every start, so one sent to a squatter after
its daemon stopped opens nothing.

<details>
<summary>Mitigation and what remains</summary>

The first request is the `/healthz` probe in `probeDaemon` (`src/runtime/daemon-control.ts`). Every start mints a new
capability (B1), so the one a state file or an open dashboard tab holds works only while the daemon that minted it
runs.

**Mitigated.** Before any probe, `lookupDaemon`, the MCP bridge's `DaemonLocator` and the session presentation check the
recorded daemon with `recordedDaemonAlive`. On macOS and Linux a pid this user may not signal (`EPERM`) is another OS
user's process, or this user's daemon seen from a sandbox that denies signals (macOS Seatbelt): it counts as the daemon
only once its engine proves the capability as below, and otherwise the state is stale and no capability is sent. On
Windows the state's engine pipe must also exist, since a live daemon always
holds it, and the engine on that pipe must answer a random challenge with an HMAC keyed by the capability
(`engineCapabilityProof` in `src/runtime/daemon/engine-proof.ts`), which never shows it the capability. That holds for a pid
this user may signal as for one it may not (this user's elevated daemon), so on Windows a reused pid of the person's
own, with the pipe name and the port held by another user, gets nothing: the state is dropped unprobed. An engine that
says nothing within the wait is taken for a busy daemon: its state is kept, and it is sent no capability, the shutdown
request of `rerail daemon stop` included. An engine of Rerail 0.1.4 or earlier has no proof and answers the challenge
404, as anyone holding the pipe's name can. A process can outlive its pipe and port: a daemon that shuts down lets go of
both before it exits, and another user can take them while its pid still runs. So a 404 counts only in a state written
by a release before the proof (its `version` before 0.1.5); from a later release the state is dropped unprobed. For an
earlier one, a lookup of the daemon (`rerail status`, `rerail daemon stop`, a hook's start of the daemon, set-up) takes
the pid for the daemon that wrote the state when its own start, read from Windows, comes no later than the `startedAt`
the state records, since a process keeps its pid for life. That daemon proved nothing, so nothing that carries the
capability or the native token goes to its URL or pipe, the health probe included: the lookup hands its callers the
state without either. `rerail daemon stop`, `rerail daemon start`, a hook's start, set-up and `rerail install --remove`
end it through its process: one call opens the process, reads its start and ends it through that handle, so the process ended is the one
whose start was read. A start later by more than 10 s and a pid this user may not signal drop the state unprobed; a
start not read, or later by 10 s or less, keeps it, and nothing is sent, as does a recorded start more than 10 s past
the reader's clock, which any process's start would come before: no lookup, stop or end takes the process for the daemon
on it. Every other reader sends such an engine nothing, but a hook whose `RERAIL_ENGINE_SOCKET` names its pipe: once
Windows names that daemon as the pipe's holder, the hook sends it the event and the capability it wrote, as for a
daemon of any release (**Engine socket** above).

**Visible when the port is taken.** A daemon that finds the port it tried first held by another process listens on
another, records the held port in `daemon.json` (`portTaken`) and says so in `daemon.log`; `rerail status` and
`rerail daemon start` name the held port and ask the person to close dashboard tabs still open on it, since those tabs
point at that process now. Dashboard links are made for the port the daemon listens on.

**What remains:**

- On macOS and Linux, if one of the person's own processes reuses the pid while another user holds `127.0.0.1:4737`,
  the probe still hands that user the capability, which belongs to a daemon that no longer runs.
- On Windows the proof travels over the pipe and the capability over the port: if the daemon ends between the two,
  another user who takes its port in that moment gets the probe, with that ended daemon's capability.
- On Windows, for an engine without the proof: a wall clock set back, after a daemon stamped `startedAt`, by more than
  the time until one of the person's own processes took its pid once it ended makes that process read as the daemon,
  and a stop or a hook's start ends it. No capability goes to it or to whoever holds the pipe's name and the port.
- A port squatter also serves the origin `http://127.0.0.1:4737`. It can read that origin's `localStorage`, which
  holds the capability of the daemon that last served it, and an open dashboard tab sends it that capability; neither
  opens a daemon started since. Its pages can also have a remembered browser's key sign a challenge (B1), which no
  daemon accepts while the squatter holds that origin: the daemon then listens on another port, and accepts a key
  only on the origin it was given on. It can also show a page that passes for the dashboard, and register a service
  worker on that origin, which outlives it: once the daemon serves that port again, the worker can stand in for the
  page, and gets the code of a link the person opens there, or the capability a remembered browser's key gets.

**What would close it:** on macOS and Linux, the same challenge on the engine socket before the probe; and a
challenge the HTTP listener itself answers before any request carries the capability.

</details>

### T3: Prompt injection through steer text

Steer text enters the agent's context with Rerail's authority ("Follow it, or tell the user."); Cursor's `stop` hook
delivers it as the next user message. Repository text in it is cleaned and capped. A rule's own `message` and `fix`
are its author's words, and whoever can make a rule run can put words in front of the agent.

<details>
<summary>Mitigations and what remains</summary>

**Mitigated** in `steerText` (`src/engine/code-rule/rerail-steer.ts`):

- **Cleaned.** Captures, paths, rule ids, tool names, message and fix text lose control, bidi, zero-width and other
  format characters, every other default-ignorable character (Hangul fillers, the combining grapheme joiner,
  variation selectors but one text or emoji selector right after an emoji), the braille blank and private-use
  characters; every other kind of space becomes a plain space. The person's headline gets the same cleaning, and a
  rule id whose letters mix scripts shows there escaped (`r\u0435rail`).
- **Flattened.** A line break inside a name or capture becomes a space, so it cannot start its own line.
- **Capped.** Place, rule id and tool name: 300 characters each; each message line 600; whole message 2,000; fix 240.
  The native engine cuts each capture to its first line and 80 characters, in JSON and `.rerail` rules alike
  (`message_capture`, `native/src/code_rule_dsl/lines.rs`).
- **Quoted and shaped.** A finding's place is inline code, so a file name cannot pose as a finding line of its own. A
  message's blank lines are dropped, and a line that opens like Rerail's own words (a steer's lead, the note before a
  rewind or a message steer, "Fix it, or tell the user") reads `(a line worded as Rerail's own is left out)`.
- **Reviewed where committed.** The repository's own `.rerail/rules/`, the packs a repository keeps and a pull request's
  rules show in a pull request's diff, and code review is the check on what they say (T1).
- **Judged by the base in CI.** `rerail scan --rules-ref <ref>` reads the rules and packs the repository keeps at
  that ref, so a pull request cannot change the rules that judge it.
- **Labelled.** The dashboard names a pack Rerail did not publish "not reviewed". It tells the person; it changes
  nothing that steers.

**What remains:**

- A rule's `message` and `fix` reach the agent as their author wrote them, within the caps, as soon as the rule runs,
  and nothing reads them first. These rules run as they are set, so each is a path for prompt injection with no person
  in the loop:
  - a rule a coding agent adds or changes in its own session (T1);
  - the repository's own `.rerail/rules/`;
  - every rule of a third party's pack, or of a pack added from a folder or tarball;
  - in `rerail scan`, a pull request's `.rerail/rules/` and the packs it keeps, when no `--rules-ref` is given.
- Captures sit unquoted inside the rule's sentences and read as prose. 255 of the 331 pack messages compose words from
  captures, so quoting would garble them.
- Rerail's own wording is matched as written: a look-alike spelling of it (Cyrillic letters, say) passes.
- A compromised Rerail pack release steers once installed; its `message` and `fix` reach the agent.
- With no engine loaded, `readStoredCodeRule` (`src/engine/catalog/rule-quarantine.ts`) accepts a stored rule on
  schema alone.

</details>

### T4: Rules are silently disarmed

Every host fails open on every failure path, so stopping, crashing (T12) or flooding the daemon turns every rule off.
Rerail must not be presented as a control the agent cannot switch off.

<details>
<summary>Fail-open paths</summary>

- `serveHook` answers `{}` to any error (`src/harness/hook-adapter.ts`).
- The launcher turns a hook's non-zero exit, a thrown error or `process.exit` included, into exit 0, with `{}` when
  the hook wrote nothing (`src/harness/hook-launcher.ts`). It runs the hook in its own process, or starts a launcher
  under the recorded node that does. Where the hook runs in the process the agent started, a native crash or an
  out-of-memory abort ends that process before the launcher can answer, so that exit code stays under the `node`
  entry; Claude Code shows it as a hook error and does not block on it. Where it runs in the second launcher, the first
  turns that crash into exit 0 too, with `{}` when the hook wrote nothing.
- The `cmd.exe` entry of Claude Code's hooks on Windows turns a recorded Node that is there but cannot start, and a
  launcher that ends in a native crash, into exit 0 with no answer, which Claude Code reads as `{}`, while the launcher's
  file is there (`cmdHookArgs` in `src/setup/harness-registration.ts`). Once the launcher is gone, or `node.exe` is
  missing from `PATH` after the recorded Node is gone, the hook fails with a hook error, as the `node` entry does.
- With no daemon running, every hook except `SessionStart` returns at once.
- A repository that is not started gets `{}`.
- A checkout a coding agent's session recorded under a repository Rerail already knew, by its remote alone, runs none
  of that repository's rules until a person accepts it (B2); a containing checkout's rules still judge its files, and
  the session-start note and `rerail status` say so.
- A Node major below the requirement does nothing.

Only Codex shows a one-time notice. Cursor's `preToolUse` answers a fixed `{permission: "allow"}`
(`src/hosts/cursor/cursor-hook-adapter.ts`); Cursor merges hook answers so other hooks' `deny` and `ask` still win.
[INFERENCE: it is not confirmed whether `allow` skips Cursor's own approval prompt.]

</details>

<details>
<summary>What keeps one repository from stalling the rest</summary>

The daemon is shared by every repository and answers their hooks on one thread, so input from one repository must not
stall checking in the others.

- **Checks give up.** The engine checks one file at a time across every workspace. An engine call of a check that has
  not answered within 60 s is given up: its workspace is closed, which frees the engine's slot at once, `daemon.log`
  names the file, and the check's audit is recorded as failed; the next check prepares the workspace again
  (`withinEngineDeadline`, `src/engine/native/engine-call-deadline.ts`).
- **Rule files are read off the daemon's thread** (`readRuleFilesInBackground`, `src/engine/rr/rr-rule-reads.ts`). A
  `.rerail` rule file the daemon has not read yet is left out as "still being read" while a child reads it under the
  describe's deadline and memory budget, two children at a time (`READS_AT_ONCE`); only a session whose own rules it
  is waits for it, tool-call rules included. A read stopped at its deadline is tried again after 5 s and after 30 s,
  the stop answered meanwhile; after that, or a stop at its memory budget, the file is not read again until its bytes
  change.
- **No blocking reads of rule files.** Rule and pack files are opened without blocking and read only as regular files
  of at most 1 MiB, and folders of rules only to 5,000 entries (B3, B5), so a pipe or a huge file in a repository
  holds no thread.

**What remains:** a call the check gave up on keeps running on its thread until the parser guard stops it (T12).
`daemon.log` and the failed audit record that a check was given up; `rerail status` gives no signal that checking has
stalled.

</details>

<details>
<summary>Where the product says so</summary>

This suits an advisory tool, and the product says so where it matters:

- **Block mode.** `rerail rules add`, `import` and `list`, mode-setting API writes (which return a `note`),
  and the dashboard ("Block (steers for now)") all say a Block rule steers in this release.
- **Stopping.** `rerail stop` and `/rerail-stop` say the shared daemon keeps running and name `rerail daemon stop`. No
  API or MCP operation stops the daemon.

</details>

### T5: Secrets reach the agent past the name-based boundary

Tool **outputs** are never returned to the agent, whatever the names; this threat concerns everything else. The
boundary judges paths by secret-like name and, where a checkout is known, by symlink target, and keeps the rules that
can quote or probe a file off secret-like files.

<details>
<summary>Mitigations</summary>

**Mitigated** by the boundary in `src/engine/path-boundary.ts` and `src/engine/transcript-boundary.ts`:

- **Secret-like names** include token files (`token`, `token.<data>`, `*.token`), `*secret*.<data>`,
  `serviceaccount*.json`, `*-key.json`, `*_key.json`, `kubeconfig`, `*.tfvars.json`, `*.sops.*`, `.git-credentials`
  and shell histories. Source files such as `token-parser.py` and `secret-manager.ts`, and `tokenizer.json` and
  `tokens.json`, stay outside.
- **Symlink targets count** wherever a checkout root is known (`checkoutPathBoundary`): a tracked
  `docs/a.md -> ../.env` is secret-like. Targets are judged by secret-like name only, so a pnpm `node_modules/<pkg>`
  link into `.pnpm/` passes. Only path-shaped words (a `/` or `\`, a leading `.` or `~`, or a dot-extension) are
  looked up on disk, and not a word that may be a URL's host and path where the lookup would reach another machine:
  on Windows a share on another machine written with `//` right after a `:`, unless `file` or `smb` stands before it
  (`//host/api` in `https://host/api` or `${SCHEME}://host/api`), and on Linux and macOS a web URL's host and path
  under the automount root `/net` (`/NET` too on macOS) on another machine, written with `//`. Every other
  path-shaped word is looked up: a `file:` or `smb:` URL's host and path, a URL's with no host
  (`unix:///run/app.sock`), on Linux and macOS a `//` word as a local path, and on Windows a share written with
  backslashes after a `:` (`/LOG:\\host\share\run.txt`), a device path (`\\?\...`, `\\.\...`) that does not go on
  to the network redirector and a share on the loopback host wherever they stand, and a drive path written with
  doubled backslashes (`"C:\\Users\\me"` in JSON) as `C:\Users\me` is. A word is read as its lookup opens it, so `.`
  and `..` names do not hide the redirector, and the loopback host in any spelling the address parser reads
  (`127.1`, `2130706433`) is this machine, as is the name the system gives it (`os.hostname()`, in any letter case).
  Every word is still judged by name.

**Mitigated** in the rules themselves (B2):

- **`.rerail` rules read no secret-like file.** A `.rerail` rule's message can quote any file its run reads, whatever
  file its finding points at, so judging the finding's own path cannot keep a secret out of it. The run is given the
  secret-like names (`SENSITIVE_FILE_NAMES`, `SENSITIVE_FOLDER_NAMES`) and reads no matching file: none is listed,
  read as input, read by `.input` or read at a base revision. A path is judged by its real path, every link on the
  way followed, and one whose real path lies outside the checkout is refused too
  (`native/src/content_store/secret_names.rs`). So a `.rerail` rule reports nothing inside such a file either.
- **Rules anyone in the checkout can write skip them.** A JSON code rule an agent last wrote in the library, through
  MCP or the CLI in its session, and a checkout's own rules, run on no secret-like path; a person's later edit of a
  library rule lifts that, and `rerail rules export` and `import` keep who wrote it.
- **A finding there says rule and file only**, with no line, clause or code, under one id per rule and file.

</details>

<details>
<summary>What remains</summary>

- Names cannot see `printenv`, or a path the shell builds at run time such as `base64 -d <<< LmVudg== | xargs cat`.
- User prompts and assistant messages pass whole.
- `violations_list`, `audits_list` and `repository_audit_entries_list` judge a finding's file by where it links from
  the folder it was recorded in, for the first 256 paths of an answer, past those by name only. A finding recorded in a
  folder outside the agent's own checkout, such as a worktree beside it, is judged by name only.
  `rerail rules evidence` judges findings by name only.
- A JSON rule a person wrote, or an installed pack's, still runs on secret-like files; only its findings there are
  withheld. So does one an agent added through the CLI with its session's variable unset, which counts as the
  person's (T1).
- `violations_list` pages and totals, and `repository_audits_list`'s `violationCount`, still count each withheld
  finding apart, so they tell how many times rules fired in a secret-like file, though not where or what.
- A relational rule ([internal testing](internal-testing.md), off by default) can still build its message from
  another file's rows.
- A link named without a separator, leading dot or extension (`notes -> .env`, read as `cat notes`) is not looked up
  on disk, so its target is not judged.

</details>

### T6: Secrets at rest

Rerail redacts secrets it recognizes in the writes listed below before they reach disk, and can erase or scrub stored
history. Secrets in unknown formats can still be stored, and nothing is encrypted at rest ([privacy.md](privacy.md)).

<details>
<summary>Redaction</summary>

**Redaction before disk** (`src/engine/secret-scrub.ts`). The scrubber covers these disk writes: stored events (prompts,
replies, tool inputs and outputs, errors), ledger entries except the text of a conversation rule added to the session,
the session's watermarks, held steers (`<host>-pending/*.json`) and the files hooks keep beside them, stored findings
and audit errors, work-link URLs, the reasons `rerail feedback` keeps, all hook failure fields except the event,
host, session, version and time in `hook-failures.jsonl`, and Rerail's `daemon.log` lines. Each file of a
session's records is written through its store in `src/runtime/session-records.ts`, which `rerail scrub` reads too.
Rule matching and steers use the original text in memory. It redacts:

- **Known formats**, as `[redacted:<kind>:<6 hex of sha256>]`: cloud, Git host, chat, payment and AI provider keys
  and tokens, Slack webhook URLs, PEM and PGP private keys, JWTs, URL passwords, and an `Authorization` header's
  credential under any scheme (`Bearer`, `Basic`, `Token`, `ApiKey` or none). Patterns start at a token boundary and
  are linear-time; `"eyJ-"` repeated over 1 MB scrubs in milliseconds.
- **Assigned values** to a secret-like key (`password`, `api_key`, `token`, ...) of at least 12 characters and 3.0
  bits per character, or of at least 12 digits whatever their entropy, as `[redacted:<kind>]`. No hash, since the
  value may be a guessable password. The secret-like word may be the key's last word or the one before it, set off by
  `_` or `-` (`SECRET_KEY_BASE`, `AUTH_TOKEN_PROD`). A quoted value may hold backslash escapes (`"…\n"`), and JSON
  text quoted once or twice (`\"password\":\"…\"`, JSON inside a shell string kept as JSON) is read too. Only a value
  that starts with `$` counts as code, not one merely containing `$`.
- **Never**, outside an `Authorization` header: hashes, UUIDs, integrity strings, `data:` URIs, code, filesystem
  paths (so `PWD=/…` stays), and word-built identifiers (`getAuthTokenFromHeader`, `kubernetes-secret-name`).

</details>

<details>
<summary>Secret-like files, erasure and removal</summary>

- **Secret-like files.** A tool result for a call naming a secret-like path is stored without its output
  (`callNamesSecretPath` in `persistEvent`, `src/runtime/runtime.ts`). The judgment goes to the session ledger
  (`secret-call`, `secret-result`), so a result arriving after a daemon restart or host reconnect is withheld too.
  Preimages of a secret-like file, or one whose text holds a secret, keep only a hash and size. A file is secret-like
  there by the path the tool named or by its real path in its checkout, so a file reached through a link to a folder
  (`conf -> .aws`) or by a Windows short name of a folder or a file (`AWS~1`, `WP-CON~1.PHP`) is judged as the file it
  is. As with text that holds a secret, the session keeps in memory the text of a file secret-like only by its real
  path, so at the runtime `rewind` can still put back a write that names the link path, unless the daemon restarts
  first, since the ledger keeps only the hash and size. A finding in a secret-like file that a session still owes its
  agent when its memory is freed, or when the daemon stops or restarts, is kept in the ledger by rule and file only,
  as its steer names it. Each steer and finding it owes then keeps the SHA-256 of each file it names, as a preimage
  does, so a file changed meanwhile drops it.
- **Rule child folders.** A `.rerail` child's folder holds source text and findings unredacted while it runs. It is in
  `rr/` in the home, private to the person (B6), and removed when the child ends. One a killed daemon or command left
  is removed at the next daemon start and by `rerail scrub`, which names one a running Rerail process still uses
  (`removeLeftoverChildFolders`, `src/engine/rr/rr-child-process.ts`).
- **Erasure.** Database writers use `secure_delete`. `rerail reset` checkpoints the WAL, runs `VACUUM`, and checkpoints
  again, so deleted history cannot be read back from the file.
- **History stored by older versions.** `rerail scrub` redacts those writes in the database, its pre-update copy, every
  recorded checkout's ledgers and held steers, `daemon.log`, `hook-failures.jsonl` and `hook-failures.jsonl.1`.
  It checks regular files at any depth under `.rerail/sessions/`, even in renamed folders, skipping links and hook
  locks. An unfinished line of a ledger or of the live hook log, or a rejected row, can still hold secrets. Scrub names
  the file or row, continues while the transaction remains open, and exits 1. It removes the rule child folders a stopped process left and
  rewrites the database file. If this account cannot list a folder, scrub names it and checks the original paths
  it can work out from the database. Other sessions or copies in that folder can keep their secrets. Daemon
  and sessions keep running: scrub rewrites ledgers and logs in place, never through a symlink, without losing
  concurrent appends. Scrub locks live held-steer files but not copies. It names replacements still in progress
  and damaged held files it cannot read as JSON. It reports a failed step (including `VACUUM`), runs the rest
  and exits 1.
  `rerail update` suggests it once.
- **Removing everything.** `rerail install --remove --delete-data` deletes the databases, every `~/.rerail-clean-*`
  backup, the content cache and every recorded checkout's `.rerail/sessions`, rather than keeping them, then
  everything else Rerail wrote in its home (device secrets included) and the home itself.

</details>

<details>
<summary>What remains</summary>

- Secrets in unknown formats, and short or low-entropy values outside a secret-like key, are stored.
- Lines that native code or Node's uncaught-error report write straight to `daemon.log` are not redacted.
- The credential inside a Digest or AWS Signature V4 header's parameters (`response="…"`, `Signature=…`) is not
  redacted.
- Rule child folders an earlier release left in the system's temporary folder (`rerail-rr-*`) are not removed by
  Rerail; the system's own temporary-file cleanup removes them.
- While a rule child runs, its folder holds unredacted source text and findings, as the content cache does.
- `<root>/cursor-pending/<sha>.json.transcript` keeps the last assistant reply unredacted, because the runtime replays
  it as turn-end text for conversation rules. Cursor keeps the same reply in its own transcript file. `rerail scrub`
  leaves it, and scrubs every other text a hand edit put in that file.
- A rule in your library is stored as written in `rerail.sqlite`, however you or a coding agent add it:
  `rerail rules add` (which `/rerail-create` runs), `rerail rules import`, the API's `PUT /api/library-rules/{id}` or
  the MCP tool `library_rules_upsert`. A `.rerail` rule is also written as its file in `created-rules/` beside the
  database, where the engine reads it. `rerail scrub` leaves both, so a key written into a rule's title, description,
  pattern or message stays.
- A conversation rule added to one session is written to the session ledger whole, as made (its title, reference and
  steer text included), and `rerail scrub` leaves it; a session resumed from the ledger gets the rule back as made.
  Only a program that runs the package's exported `RerailRuntime` with `RERAIL_EXPERIMENTAL_CONVERSATION_RULES=1` adds
  one; OMP and Pi keep theirs in their own session files.
- Assigned values made of words joined by `_`, `-`, `.` or camel case are kept, so `correct-horse-battery-staple`
  assigned to `password` is stored.
- The uninstall that keeps your data leaves the database in the Rerail home, which `rerail scrub` scrubs once Rerail is
  set up again. `rerail scrub` does not touch the `~/.rerail-clean-*` backups an uninstall by Rerail 0.2.6 or earlier
  made.

</details>

### T7: Malicious update or dependency

Rerail installs from npm without install scripts, with pinned dependencies, and checks registry signatures before staged
code runs. No Nera-held signature is verified ([distribution-model.md](distribution-model.md)).

<details>
<summary>Mitigations</summary>

**Mitigated** (`src/setup/updater.ts`, `src/runtime/npm.ts`, `scripts/release/shrinkwrap*.mjs`):

- **No install scripts.** The core install runs with `--ignore-scripts`; every production dependency ships prebuilt.
  The engine packages have no scripts: the engine is a file Rerail loads, never something an install builds or fetches.
- **Pinned dependencies.** The tarball ships an `npm-shrinkwrap.json` generated from `package-lock.json` at pack time.
  The release workflow fails if it is missing or stale.
- **Pinned engine.** The same shrinkwrap pins the six engine packages, each by exact version and by the sha512
  integrity of the tarball the release packed. The release workflow fails unless the tarball pins all six that way
  (`scripts/release/shrinkwrap-pack.mjs check`).
  - **The managed install** names its engine package in the install, which npm then resolves without core's
    shrinkwrap. So the updater compares the integrity npm recorded for the installed engine package with core's pin
    and discards the install when they differ. Where npm recorded no SHA-512, because its registry gave only a SHA-1,
    npm hashes the tarball it installed, and an install it cannot hash is discarded too.
  - **Plain npm** (the npx copy, `npm install -g`, an update run by Rerail 0.1.5), on npm 10 and 11, installs the
    engine packages from core's shrinkwrap entries and checks each tarball against its pinned integrity. One that does
    not match is left out, with exit code 0: Rerail then has no engine and says so, and no other bytes are loaded in
    its place.
- **Published before core.** A release publishes the six engine packages, reads each one's integrity back from the
  registry, and publishes core only when all six equal what it pins. A version of an engine package that someone else
  published first fails that comparison, and its core is never published.
- **Repository `.npmrc` ignored.** `npm view` runs from an empty temporary folder, so that file cannot pick the
  registry.
- **Signatures before code.** Before the health check runs staged code, `npm audit signatures` checks registry
  signatures and provenance attestations of everything installed, the engine package among them. Failure aborts the
  update and leaves nothing staged.
- **Pack files read as data.** Whoever made a pack (npm, a tarball, a folder, or a folder `.rerail/rerail.json` or `.rerail/packs.json`
  lists), it is refused unread when any file Rerail reads from it is a symbolic link, a pipe or larger than 1 MiB, and
  why it is refused names the file without quoting it (B5).

</details>

<details>
<summary>What remains</summary>

- A registry without signing keys, such as a private mirror, gets a warning and the update proceeds.
- The trust anchor is npm's provenance from the release workflow, for the engine packages as for core. Their
  integrity pins tie an engine to its core; they do not vouch for the core.
- An install of core by plain npm (the npx copy, `npm install -g`) is not audited: only the managed install runs
  `npm audit signatures`.
- [INFERENCE: npm 12 no longer reads a dependency's `npm-shrinkwrap.json` (npm's changelog; not run here). Under it,
  plain npm resolves core's dependencies afresh and applies none of the shrinkwrap's pins, the engine packages'
  integrity among them. The managed install's own comparison still reads them.]
- Packs fall back to the `next` dist-tag (`PACK_FALLBACK_TAG`) when the channel has no matching version.
- `ensureSqlite` may run `npm rebuild better-sqlite3`.
- The model manifest sits beside the weights, so whatever can replace the package can replace both.
- [INFERENCE: `npm audit signatures` needs Sigstore data, so an update without internet access fails closed.]

</details>

### T8: Repo-planted `.rerail/` redirects or exposes ledgers

A repository could commit a `.rerail/` folder to redirect or expose session ledgers. Rerail refuses symlinks there,
keeps its own `.gitignore`, and on Windows gives a records folder it did not make an ACL under which each record is its
maker's alone.

<details>
<summary>Mitigations and what remains</summary>

**Mitigated** (`src/engine/storage/ledger-paths.ts`):

- Every folder from the innermost `.rerail` down is checked with `lstat`; a symlink or non-folder is refused. Ledger
  and pending-steer files open without following a symlink (`openNoFollow`).
- A refusal names the path in the daemon log, and the hook fails open.
- `ignoreInGit` rewrites `.gitignore` in the default root whenever it is not Rerail's own `*` file, so a planted `!*`
  cannot expose ledgers to `git add -A`; a rewrite that fails fails the session. It writes it `0644` whatever the
  umask, so every account's Git reads it. It keeps one only when it is another account's to write: a file this account
  may not read whose owner and records folder's owner are both another account (a folder's owner rewrites it; on
  Windows, where no owner is read, one this account may also not add a file beside), or none at all where this account
  may not add a file, as in a records folder another account repaired. A refused write left to that account is named
  in the daemon log.
- A `.rerail/sessions` the repository's own commit makes, which on Windows outside the profile folder takes its
  parent's ACL, is given one of its own when the daemon first opens a session there: each file and folder in it, those
  already there included, grants its maker, SYSTEM and Administrators alone, and an account an entry the folder
  inherits let add a folder there may still add one, never list it (an allow entry set on the folder itself for such
  an account stays, with that right added; an account a deny entry set there names is given nothing). Every `icacls`
  on the records folder or a folder in it runs with `/l`, so a junction swapped in
  for one cannot redirect a grant to a folder this user owns. That session's own folder is private before the session
  writes (`makeLedgerFolder` with `repair`). Elsewhere it loses the group's and others' read, and gets the sticky bit
  while they may still add to it (`2775` becomes `3731`, `0777` `1733`, `0755` `0711`): no other account lists it, one
  that shares it still makes its own `0700` session folder there, and none of them can rename or remove this account's
  entries (its session folders, its `.gitignore`). On Windows, one
  whose ACL Rerail cannot read or change is named in the daemon log. Only the checkout's default records folder is
  repaired: a `RERAIL_STORAGE_ROOT` below a `.rerail` folder is checked for symlinks but keeps its mode and ACL.

**What remains:** a `RERAIL_STORAGE_ROOT` outside any `.rerail` folder is not checked; one inside a `.rerail` folder is
checked for symlinks but neither repaired nor given a `.gitignore`. Replayed ledgers are still
trusted state; planting one needs the session id, whose hash names the folder.

</details>

### T9: Capability exposed with `--allow-remote` or `--public-host`

A daemon other machines can reach must use TLS, and Rerail's clients pin its certificate before sending the
capability.

<details>
<summary>Mitigations and what remains</summary>

**Mitigated** (`src/daemon/daemon.ts:loadDaemonTls`, `src/runtime/daemon-control.ts:daemonFetch`):

- `rerail daemon start --tls-cert <pem> --tls-key <pem>` serves HTTPS, and never serves with a key file other users
  could read. When that key is a file this account reads, it parses as a private key and `--tls-cert` names its
  certificate, the daemon serves this computer alone (`serveRerailDaemon`), on three conditions:
  1. Loopback only. It starts again without `--host`, `--public-host` and the TLS files, so it binds `127.0.0.1` over
     http, as a daemon started with no options does, and never off loopback; a restart at its heap ceiling relaunches
     it the same way (`--remote-refused`), even once the key is fixed. Other machines reach nothing.
  2. The start does not report success. `rerail daemon start` exits 1 when it asked for other machines
     (`--allow-remote`, `--public-host`), with the refusal on stderr, and so does a later start that asks for them and
     finds this daemon running; the loopback daemon keeps running. `daemon.json` (`remoteRefused`), `daemon.log` and
     `rerail status` name the key and the command that makes it private.
  3. A missing or unreadable key is still an error. Any other `--tls-key` that was refused before stops the start
     with the exit code and message it had: a missing or misspelled path, a folder, a FIFO, a file this account may
     not read or another program holds (a lease, or on Windows an oplock not given up within 2 s of the open), one
     over 1 MiB, one that holds no private key (the certificate, when the two are swapped), or one whose readers
     cannot be read (`Get-Acl` failing on Windows). A `--tls-cert` that cannot be read, holds no certificate or is
     not the key's stops it too, with the message it gets beside a private key, a folder's naming the folder; a held
     one, a FIFO or one over 1 MiB gets the key's refusal. On Windows a Node process opens both files first, so that
     an oplock keeps it waiting and not the daemon. It says that it began and that it opened them on a pipe of its
     own, which nothing a NODE_OPTIONS preload prints reaches; when that process cannot start, ends before it opens
     them, or has not begun within 10 s, the start stops with the key's refusal and a line saying why.
- A daemon other machines can reach (judged from its bind address or `--public-host`) refuses to start without TLS
  unless `--insecure-http` is passed.
- `daemon.json` records the certificate's SHA-256. Rerail's clients (probe, MCP bridge, CLI, native session client)
  check that fingerprint on the TLS connection before sending anything, so the capability never reaches another server.

**What remains:**

- `--insecure-http` sends the capability in clear.
- The dashboard link carries a one-time code in its query string. Until a browser uses it, within 5 minutes, it opens
  the dashboard for whoever holds it, so it is only as private as where it is pasted.
- The daemon rate-limits nothing.
- The capability gives full `person` access.

</details>

### T10: Files and directories not kept private

On Unix, Rerail creates its files private and tightens existing ones. On Windows, which ignores modes, a Rerail home or
`.rerail\sessions` folder Rerail makes outside the profile folder gets an ACL for the person, SYSTEM and Administrators
alone, and a records folder another program made one under which each record is its maker's alone
([B6](#b6-data-at-rest)).

<details>
<summary>Mitigations and what remains</summary>

**Mitigated on Unix** (`src/engine/storage/private-files.ts`, `native/src/content_store/private_files.rs`):

- The content store's folder is created 0700 and its database 0600; SQLite gives `-wal` and `-shm` the same mode.
- On open, Rerail tightens the home and these files if other users could read them and the person owns them:
  `rerail.sqlite*`, `harness.sqlite*`, `daemon.json*`, `access-token*`, `daemon.log*`, `claude-status-lines/`, `created-rules/`, `*.pre-update`. It
  never follows a symlink to do so. `claude-status-lines/` or `created-rules/`, when other users could enter it, is
  tightened with all it holds, what is in it first; a folder whose name only starts with one of these names, as a
  backup folder beside the database, is tightened alone. A folder named with `--database` keeps the mode it has unless
  Rerail makes it; these files in it are tightened all the same.
- The rule-pack staging folder is created 0700.

**Mitigated on every system** (`src/daemon/daemon.ts:loadDaemonTls`): a daemon TLS key other accounts can read, by its
mode bits or on Windows its ACL, is never served with. Rerail leaves the key as the person made it and names the
command that makes it private; meanwhile the daemon serves this computer alone on T9's three conditions: loopback
only, a start that asked for other machines exits 1, and a key that is missing, unreadable or no private key stops
the start.

**What remains:** any new data file in the home must be added to that list.

</details>

### T11: Repo-controlled environment and configuration redirect Rerail

Environment variables and settings a repository controls can change which code Rerail loads and where it writes. In
most hosts such a repository can already define its own hooks, so this mostly matches the host's trust model. Rerail
should not widen it.

<details>
<summary>Inputs that redirect Rerail</summary>

- `RERAIL_ENGINE_PATH` is `require`d as a native addon (`src/engine/native/native.ts`).
- Without it, and outside a checkout, the engine is the `.node` file of this system's engine package, looked for in
  two places only: the `node_modules` of Rerail's own package, and beside Rerail's package in the scope folder it is
  installed in. It is loaded only at Rerail's exact version. Rerail does not use Node's own lookup, which goes on
  through every `node_modules` folder above an install: an install left without its engine (T7) fails to load, and
  takes no engine from a folder above it.
- `RERAIL_ENGINE_SOCKET` names where hooks send full events.
- `RERAIL_HOME`, `RERAIL_STORAGE_ROOT`, `RERAIL_DATABASE` and `RERAIL_CONTENT_STORE_PATH` move data.
- `RERAIL_EXPERIMENTAL` and `RERAIL_EXPERIMENTAL_<FEATURE>` turn on [internal-testing](internal-testing.md) features
  for the process that has them. A daemon started from an environment the repository controls (direnv, say) can so
  run the remote sink, sending to a remote already added, or conversation rules the repository stores. Off, an
  experimental feature's API operations are no MCP tools.
- Git calls inherit `GIT_*`, and an absolute `PATH` entry outside the repository decides which `git` runs. "The
  repository" is only the nearest one above the process's working folder, so entries in an outer checkout around a
  nested worktree or submodule are not skipped, nor is any repository's when the process started outside it. The
  daemon finds Git once, from the folder and `PATH` it started with, and keeps it. A daemon a coding agent's session
  launches (a hook's autostart, OMP's and Pi's attach) starts with the `PATH` the person's own last daemon start
  recorded (`~/.rerail/daemon-path.json`: that start's trusted entries alone, owner-only), not the session's; a start
  counts as the person's only without a coding agent's variable (`CLAUDECODE`, …) and without the mark a session's
  launch passes on to the daemon and all it starts (`RERAIL_SESSION_LAUNCH`). Both are no boundary: an agent can unset
  them, and so record its own `PATH`, as it can run any command the person can. With no record, the session's `PATH`
  decides. The daemon alone looks again, from the same folder, `PATH` and repository and by the same checks, only when
  a start of the Git it kept finds no program there it may run (`ENOENT`, `EACCES`). That call waits for the look
  only within its time limit and until it is stopped: then it fails as its start did, and the look goes on for the
  calls after it. A hook or a command never looks again: such a start fails that call, and the next process looks for
  Git afresh at its first call. The daemon alone also asks whether the home share `HOMEDRIVE` and `HOMEPATH` name is a
  folder, to put that home's `bin` on `PATH` as Git for Windows' launcher does; a hook's or a command's Git gets both
  homes' `bin`, the share's first.
- A Git call that reads worktree files reads or lists the repository's config, then runs as a Git process that reads
  the config again: a writer that changes the config, or a file it includes, between the two can have its filter
  driver started, as the person's own `git status` would start it (`src/engine/git.ts`). The person's own Git LFS
  runs the programs a repository's config names under `lfs.extension`. A Git older than 2.31 runs a repository's
  filter drivers in Rerail's calls, as it runs them for the person.
- If the recorded `node` is gone, the hook falls back to `node` on `PATH`, which a version manager or direnv can shim.
  Claude Code's hooks on Windows run `cmd.exe /d /c` by its System32 path, which looks for that fallback `node.exe` on
  `PATH` alone, never in the hook's working folder (`src/setup/harness-registration.ts`). Set-up writes that path only
  when `SystemRoot` makes it a full path, from a drive's root folder (`C:\`) or a UNC share, `cmd.exe /d /c exit 0`
  started there at set-up ends with exit 0, and `cmd.exe` reads each path of the entry as one word, and `node`
  otherwise: Windows completes any other path from a current folder or drive, and a hook's current folder is the
  repository it runs in. Set-up reads no `PATH` to choose the entry.
- The Claude status-line wrapper runs an inherited `statusLine` command, re-read from the working directory's
  `.claude/settings*.json`, through a shell: `shell: true`, or Git Bash's `bash -c` on Windows when Rerail finds one
  (`src/hosts/claude/claude-status.ts`, `src/setup/claude-status-store.ts`).
- Claude Code's status command on macOS and Linux has its shell read `claude-status.sh` from the installed package and
  print `<Rerail home>/claude-status-lines/<session id>`, which the daemon writes (0600, in a 0700 folder). The session id comes
  from Claude Code's JSON on stdin; the script takes only `[A-Za-z0-9_-]`, so an id cannot name a file outside the
  folder. The lines hold terminal escapes (colour, OSC 8 links); the daemon strips control characters from every
  label and address it puts in them (`src/presentation/claude-status-files.ts`).
- `hooks/cursor.json` uses the relative path `./dist/hosts/cursor/cursor-hook.js`. [INFERENCE: exposed only if Cursor
  runs plugin hooks with the project as working directory. `rerail setup` writes absolute paths.]

</details>

### T12: Native engine crash, hang or runaway memory

The engine parses repository files inside the shared daemon, not in a separate process. A crash there takes the
daemon down and disarms every rule (T4). A parse that never ends holds a thread, and one that allocates without limit
can take the machine's whole memory, pushing the person's own work into swap: a few bytes of ordinary-looking source
in a language a hand-written parser reads can be enough when that parser has a bug. A parser guard, a memory ceiling,
a deadline on each check, panic containment and fuzzing reduce this.

<details>
<summary>Mitigations</summary>

**Mitigated** (`src/api/http.ts:requestBodyLimit`, `src/daemon/daemon.ts`, `src/daemon/memory-ceiling.ts`,
`native/crates/tape_format/src/guard.rs`, `native/src/code_rule_dsl/value/names.rs`, `native/src/panic_boundary.rs`):

- **Parser guard.** The hand-written parsers stop a parse whose token buffer outgrows its source, and read the check's
  budget as they go; a regex's automaton compiles within a size limit (B3).
- **Memory ceiling.** A thread of its own reads the daemon's resident memory, which counts what the parsers allocate,
  every 200 ms. Past the ceiling (half the physical memory, or `RERAIL_DAEMON_MEMORY_MB`) the daemon restarts. The
  watch ends the process, saying why in `daemon.log`, when the restart has not brought it back under within 10 s, or
  when memory grows a quarter past the ceiling (at least 256 MiB) first.
- **Check deadline.** An engine call of a check that runs past 60 s is given up and its workspace closed, so the
  engine's slot is free for other repositories' checks (T4).
- **Body limits.** Over 4 MiB on `/api` or `/mcp`, or 256 MiB on `/native`, gets `413`.
- **Timeouts.** `headersTimeout` 10 s, `requestTimeout` 60 s. `/mcp` sends one JSON response per request, so these
  cannot cut a stream.
- **Malformed names table** is a rule execution failure (`adapter-error`), not a process abort. The build refuses a Git
  LFS pointer in place of `names.bin`; `install --root` does so for any LFS-tracked file.
- **Model health.** `/healthz`, `rerail status` and the dashboard header check `model/` against `manifest.json` and
  name the failing file. `rerail status` exits 5 when the model is not ok.
- **Rust panics.** A panic unwinding out of a Node-API callback aborts the process, so:
  - Every native export that touches repository content, workspace state, rules or the model is
    `#[napi(catch_unwind)]`.
  - Every `AsyncTask::compute` runs through `contain_panic`, because it runs on a libuv worker inside napi-rs's own
    `extern "C"` callback, which the attribute does not reach.
  - A contained panic becomes a rejected call.
  - Workspace state sits behind a `std::sync::Mutex` the panic poisons. The next call to meet it closes the workspace
    (`close_poisoned`); it and every later call fail as on a closed workspace, which the host does not retry. That
    session's checks fail rather than run on half-updated state.
  - The CPU slot serializing applies guards no data and cannot be poisoned, so one panicking apply does not block the
    next in any session. It is a lease that a closed workspace no longer holds, so closing the workspace of a check
    given up frees it even while that call runs on.
- **Fuzzing.** Each language's lean parser has a `cargo-fuzz` target (`native/fuzz/`), run under AddressSanitizer with
  debug assertions and overflow checks, each input capped at 2 GB and 10 s: a minute a target on a pull request that
  changes the parsers or the crates they build on (`ci.yml`), twenty minutes a target every night (`fuzz.yml`), from
  seed corpora for C#, Go, Java, Kotlin, Scala and Swift. A failing run keeps the inputs that failed.

</details>

<details>
<summary>What remains</summary>

- A segmentation fault in a C external scanner or in `unsafe` code, an allocation failure (the Tree-sitter allocator
  aborts), or a panic on a thread Rerail spawned still takes down the shared daemon and disarms every rule (T4).
  Parsing is not isolated in a separate process.
- Parse aborts are cooperative. A stuck external scanner is not interrupted, and a lean parser's loop that reads no
  token is not either; a check given up at its deadline leaves that thread running.
- A restart at the memory ceiling disarms every rule until the daemon is back. `rerail scan` has no ceiling of its
  own. In the browser (wasm) build the budget is not read inside a parse, and a parse that passes the token cap
  aborts the instance.
- `unsafe` code is widespread, and a parser bug there can corrupt memory rather than be refused. Counted as `unsafe`
  blocks, functions and impls: about 135 in `tape_format`, 125 in `simd8`, 235 in `blocks`, 95 in `compiler`, 125 in
  the engine's `transducer/packed`, and 105 across the lean parsers. Others sit in the engine's platform, SQLite and
  profiling code, among them `git_workspace.rs` (`openat`), the mmap read cache and a lifetime `transmute` in
  `matcher/embedded/`.

</details>

### T13: CI and release compromise

These are maintainer risks, not user risks. Actions are pinned by commit SHA, and no job that reads a fork pull
request's code holds a secret: the Rerail check (below) hands the app key only to a job that reads none.

<details>
<summary>Mitigations</summary>

- **Pinned references.** Every `uses:` under `.github`, including first-party actions, the reviewer workflow and
  composite actions, is pinned to a commit SHA with a version comment; Dependabot updates them. `npm run check:pins`
  parses each workflow and composite action as YAML and fails on any `uses` key, in any YAML form, that names neither
  a full 40-hex commit SHA nor a local `./` path, and on a file it cannot parse; it also keeps each reviewer caller's
  `reviewer_ref` equal to its `uses:` SHA (`scripts/deps/sync-pins.mjs`).
- **Fuzzing tools pinned.** The fuzz jobs (T12) install cargo-fuzz from crates.io at one exact version with its own
  lockfile, on the dated nightly toolchain `native/fuzz/rust-toolchain.toml` names, with a read-only token
  (`.github/actions/cargo-fuzz`). They hold no secret. They run nightly on main, on a manual run, and on a pull
  request that changes the parsers, a fork's included; never on Dependabot's.
- **Reviewer never sees forks.** `reviewer.yml`'s `same-repo` job holds no secrets, has a read-only token, and calls the
  reviewer only when the pull request's head repository is this one. No trigger, a maintainer's comment command
  included, gives a fork pull request's review the model key or the app key.
- **Reviewer approval is bounded.** `reviewer.yml` sets `allow_approve: true`, and main requires one approval with no
  code-owner requirement, so the bot's approval is enough to merge. The verdict is the reviewer's own policy, not the
  model's: it approves only with nothing blocking, CI passed, no high-risk path from REVIEW.md touched, and no
  escalation, which keeps `.github/`, packaging, migrations, release scripts and the user-facing surfaces (the
  dashboard, tray, terminal status, command line, skills and plugins) in front of a person. A user-facing change
  outside those paths reaches a person only when the model escalates it (REVIEW.md, "User-facing changes"), a judgement,
  not a path rule. Only contributors push branches here, so a prompt injection in a pull request's text needs a
  contributor to open it.
- **The Rerail check holds no key where it reads the pull request.** `reviewer-check.yml` runs on
  `pull_request_target` for every pull request, a fork's included, so the rules and the pass rule come from the base
  branch, and it hands the called workflow the app key without a same-repository gate. Its safety rests on the called
  workflow, read at `check.yml@10f3c4e7` (Reviewer v0.3.1 with neralabs/reviewer#31 and #33): the `scan` job checks the
  pull request out as data with `contents: read`, no app key, no secret and no Actions cache, after it has uploaded the
  reviewer's own source. That job installs with `rerail config install` (decision 0807), run with npx from the
  reviewer module's own folder, never the pull request's checkout, so a `.npmrc` in the pull request can't choose the
  registry. The installer is npm's `@neralabs/rerail@latest`, or `@canary` while `latest` has no `config install`. It
  reads the base branch's `.rerail/rerail.json` (no symlink followed) and installs the exact core and packs its channel
  resolves to, the core checked against the registry signatures. The `check` job, with no `GITHUB_TOKEN` scopes, is
  the only one that names `REVIEWER_APP_PRIVATE_KEY`. It mints a neralabs-reviewer token with `checks: write` only,
  runs the reviewer source the scan uploaded before checkout, and posts the check from the scan's results, which it
  validates first. No job asks for more than the caller's `contents: read`. No model runs, and nothing goes to the
  Rerail remote. Moving the pin means reading `check.yml` again. The check is report-only: main's ruleset does not
  require it.
- **No branch code beside the write token.** `dependabot-pins.yml` runs branch code in a read-only job that uploads a
  patch; a second job applies only pin-file changes, then mints the write token and pushes.

</details>

<details>
<summary>What remains</summary>

- `release.yml` runs on any `v*` tag; the `release` environment approval is the only gate.
- The core that the review (`reviewer.yml`) and the Rerail check (`reviewer-check.yml`) run is the newest release npm
  has in the `core` range of the base branch's `.rerail/rerail.json`. While that range admits the 0.3.2 canaries and
  0.3.2 is unreleased, that is a `release-canary.yml` publish: the nightly run after a core-changing merge to main, or a manual run, publishes one, through
  an environment with no required reviewer, so it is as trusted as main itself, not as a `release` approval. The
  scan holds no key and reads the pull request as data; what such a core gets wrong is the check's verdict and the
  findings the review is shown. The range's upper bound keeps a new core line behind an edit to that file.
- An approval, the bot's included, survives later pushes: main's ruleset does not dismiss stale approvals, so a
  contributor can push to a branch after it is approved and merge it unreviewed.
- `scripts/host/host-auth.ts` (developer smoke runs) copies an access-only OAuth token (no refresh token) into a
  sandbox, 0600 in a 0700 folder, and deletes it and its SQLite journal files when the run ends, failures included.
- The `.node` binaries ship without a separate signature and rely on provenance.
- Seven npm packages publish from the release workflow, not one. Each has its own trusted publisher and publishing
  access setting on npmjs, set by hand ([runbook](publishing-the-engine-packages.md)); one left open to tokens, or to
  another workflow, is a way to publish under that name.

</details>

### T14: Smaller local exposures

Minor ways another OS user on the same machine could see Rerail's secrets or state.

<details>
<summary>Mitigations</summary>

- **Device key** goes to `security -i` on stdin, not `argv` (`src/activation/device-keystore.ts`).
- **Engine socket** lives in `tmpdir()/rerail-<uid>/`, checked before `listen` to be the person's own, 0700 and not a
  symlink (`src/runtime/engine-service.ts`). On Windows it is a named pipe, which any local user could create first
  under its predictable name. The daemon asks the holder to answer a random challenge with an HMAC keyed by the access
  capability (`src/runtime/daemon/engine-proof.ts`), so the holder never sees the capability; one that cannot answer is not
  this home's engine, and the engine listens on that name with a random suffix. On Linux another user can create that
  folder first; the daemon then
  listens in a `run` folder beside its database under the 0700 Rerail home (`chooseEngineSocketPath`) and records the
  path in `daemon.json` for hooks. Start fails only if no folder is usable, naming each folder, why it was refused,
  and who must remove it.
- **Error text.** `app.onError` returns a generic error and logs the detail.

</details>

<details>
<summary>What remains</summary>

- `openInBrowser` puts the dashboard link in `argv` (`/usr/bin/open`, `xdg-open`), readable by other users via `ps`
  while the process runs. The link carries a one-time code, which the first browser to use it spends. Accepted: the
  window is short. The opener runs by its absolute path on macOS. On Linux `xdg-open` is taken only from `PATH`
  entries Git's search trusts, and runs with only those entries on `PATH`, the caller's other variables less `BROWSER`, the loader and toolkit
  plugin variables (`OPENER_DROPPED_VARIABLES`) and any `XDG_CONFIG_*` or `XDG_DATA_*` handler folder outside the
  trusted entries, so a repository's environment cannot put its own program there to receive the link
  (`browserOpener`, `openerEnvironment`, `src/runtime/daemon-control.ts`). When their output is not a terminal, as a
  coding agent's shell runs them, `rerail manage` and `rerail daemon start --open` ask the daemon to open the page, so
  the code never reaches their output.
- The enforcer's spool in `tmpdir()` survives a crash.
- On Windows a hook learns that the pipe `RERAIL_ENGINE_SOCKET` names is the home's daemon on one connection (Windows
  names the process serving the pipe, or the engine there proves it holds the capability) and sends the event, with
  the capability, on another, then the receipt of a steer the event's answer carried (`POST /receipts`), with the
  capability too, on that connection after the answer, or on a new one once that connection has been idle 5 s. The
  time between the two is not short. A Claude Code or Codex hook checks before it
  waits for its session's lock, up to 30 s (`LOCK_WAIT_MS`); so does a Cursor hook, and one that reads its transcript
  then sends each new line, and its own event, on that one check. A proof the hook's start check got counts for up to
  12 s (`HOOK_DAEMON_WAIT_MS`). A one-shot tool hook that looks up the running daemon without `RERAIL_ENGINE_SOCKET`
  can also reuse a proof from that check for the same daemon record, for at most 12 s. The event stream and ordinary
  daemon lookups still ask for a fresh proof. After Windows has answered, the event's own connection can wait up to 30 s for a free
  instance of a busy pipe, as Node's connect does (the check's own wait for an instance, `ENGINE_ANSWER_WAIT_MS`, is
  as long). If the daemon ends in that time and another user creates a pipe of that name, that user gets the event and
  the capability. The other user cannot end the daemon to open that window. What would close it: the same check on
  the connection that carries the event.
- On Windows a hook still writes the proof's challenge (T2) to a pipe no one has shown to be the home's daemon in two
  places: its start check asks the pipe `daemon.json` names, as every reader of `daemon.json` does before it sends the
  capability (`windowsRecordedDaemon`), and the lookup of the pipe `RERAIL_ENGINE_SOCKET` names asks it where Windows
  cannot be asked, as when the native engine does not load in the hook's process or predates that question, or where
  no pipe of that name was there when Windows was asked and one is there by the proof. Node opens a pipe without
  `SECURITY_SQOS_PRESENT`, so a process serving that pipe that holds `SeImpersonatePrivilege`, as a service account
  does, can act as the person's account once it reads that write. The challenge carries no secret. The lookup sends
  nothing, not even the challenge, to a pipe Windows names as another process's, or to one that refuses to let Windows
  say which process serves it; it opens the pipe asking only to read its attributes, which every open of Node's client
  asks too, so no pipe a hook could write to refuses it. What would close the start check's part: asking Windows first
  there too, as the lookup does.
- `/native/session` still returns `error.message` in its `400`s.
- A `.git` gitlink in an archive (not a clone) can point at another repository's common directory and take its
  `rerail-repository-id` when a session starts in that folder; unless that clone's Git lists the folder as a worktree,
  the record is not accepted, so the folder runs none of that repository's rules, its sessions are filed under none,
  and its coding agent reaches that repository through no MCP tool until a person accepts it (B2). A path a tool call
  names gets no such thing: a checkout is recorded from one only when a recorded checkout of that clone shares its
  common directory and its `git worktree list` names it (`recordStartedWorktree`), and only in a started repository.
  That is not a barrier to an agent, which can run `git worktree add` itself, as it can declare a submodule
  (`declaredSubmodules`).
  What it gains is another checkout of the same repository, judged by the repository's rules at the same paths within
  it, and its own `.rerail/rules`, which run as they are set, in that worktree alone: Rerail records the rule files of
  main checkouts only, so they reach no other checkout until merged (T3). A `.git` file it writes without
  registering a worktree takes no files from the checkout around it. One walk, shared by the repository's sessions,
  reads the files of every such worktree. A change there steers only a session whose tool call ran in that worktree as
  it was written, by the folder the host's hook names; a change no session made is recorded once, in Log, as the
  repository's. An agent that writes into another worktree from a call running elsewhere is therefore not steered on it,
  though the write is recorded; and one whose call runs in that worktree at the same moment as another's write takes it
  too, which only steers it on code it did not write.

</details>

### T15: An agent saves a command the daemon later runs as the person

[Merge Assist](merge-assist-v1-build.md) is experimental: nothing of it runs unless `RERAIL_EXPERIMENTAL_MERGE_ASSIST=1`
(or `RERAIL_EXPERIMENTAL=1`) is set for the daemon and the CLI, and then only in a repository a person turned it on
for ([Internal testing](internal-testing.md#merge-assist)). Where it runs, it adds Rerail's first network reads of
its own and a command the person chooses, which the daemon runs on every conflict event.

**The threat.** The conflict hook command (`rerail merge-assist settings --hook-command '<json argv>'`) is saved in
`rerail.sqlite` (`settings:<repository>` in `merge_assist_state`) and run by the daemon, as the person and outside any
coding agent's sandbox, on each `detected` and `closed` event of every checkout of the repository, until someone
removes it. An agent that can run the `rerail` CLI can save one, and so gets commands run outside its sandbox after
its session ends. In Claude Code, Rerail's CLI is in `sandbox.excludedCommands` (T1), so it runs outside the sandbox
through the person's permission rules; no command file pre-approves `rerail merge-assist`, so the host asks the person
first, except in an auto-approve mode.

<details>
<summary>Mitigations</summary>

- **Off by default**, twice: the experimental switch, then the per-repository opt-in. With the switch unset, its
  operations answer `404 experimental-off` and are no MCP tools, the CLI refuses, and the daemon runs no hook command,
  even one saved earlier (`mergeAssistExperimentEnabled` in `src/engine/experimental-features.ts`). The switch keeps
  people from coming on the feature by accident; it is no barrier to an agent with a shell, which can set the variable
  for its own `rerail merge-assist` command and may be able to restart the daemon with it set.
- **People only on MCP:** `merge_assist_settings_set` (turning it on, setting the command) and
  `merge_assist_conflict_dismiss` answer an `agent` `403 agent-not-permitted`. An agent may read the status and the
  settings of its own repository, and scan only its own checkout and the checkouts inside it.
- **No shell:** the command is an argv array of 1–64 strings run with `shell: false` from the checkout's root; the
  conflict reaches it on stdin only, never in argv, with `RERAIL_CONFLICT_EVENT` and `RERAIL_CONFLICT_ID` added to the
  person's environment. A 1–60 second timeout ends its process tree (a POSIX process group, `taskkill /T` on Windows),
  and stopping the daemon ends every running one (`src/runtime/merge-assist/hook-command.ts`).
- **Its answer is data:** at most 4 KiB of JSON, `note` and `status` cut and stripped of control characters before
  they reach the agent's note or the footer.

</details>

<details>
<summary>What remains, and the rest of Merge Assist's surface</summary>

- An unsandboxed agent, or one in an auto-approve mode, can save a hook command through the CLI or `/api` (always
  `person`, T1), with `RERAIL_EXPERIMENTAL_MERGE_ASSIST=1` in its own command's environment if the switch is unset, as
  it can run any other `rerail` command; this one outlives the session. The dashboard's Merge Assist
  page and `rerail merge-assist settings` show the saved command.
- **Subprocesses:** `gh` (`auth status`, `pr list`, `api` with `GET` only) with the person's own sign-in, prompts and
  colour off and Enterprise tokens stripped, from the temporary folder, with a 20 second timeout and a 4 MiB output
  cap; and the hook command above. Git runs with hooks, fsmonitor, external diff and textconv off.
- **Other people's text** (branch names, commit subjects, pull request titles, logins, hunks) reaches the agent's
  context as labelled, quoted, capped one-line data in a note that says it is not an instruction (T3), and the dashboard
  only as text nodes, linking a pull request only to its GitHub URL.
- **Stored data:** each checkout's conflicts (both sides' summaries and contested hunks; a dismissed one keeps
  everything but its hunks and evidence: its files, each side's summary, location, ref, sha and url, and the hook
  command's last note, status and error), its last scan, the `gh` sign-in state and login, the notes each session was
  handed, and the hook command ([privacy](privacy.md)). Turning Merge Assist off clears the conflicts, scans and `gh`
  sign-in state; `rerail reset` clears the notes of the sessions it removes; the hook command stays until someone
  removes it.
- **Routes and tools:** `merge_assist_get`, `merge_assist_settings_get`, `merge_assist_scan`,
  `merge_assist_settings_set`, `merge_assist_conflict_dismiss` ([reference](reference.md#merge-assist)).

</details>

## Keeping this model current

Update this page whenever Rerail's attack surface changes, that is, when a change:

- adds a daemon route, MCP tool or caller kind;
- changes what is stored, or what an agent can read back;
- adds a subprocess, environment variable or file Rerail writes inside a checkout;
- changes how code or packs are fetched.

A change that closes a threat updates its entry in the same pull request.
