# Reference

Rerail in detail: rules, the database, install, updates, the daemon and its API, audits, and internal-testing surfaces. Start with the [README](../README.md) for an overview.

## How rules work

Rules live in the Rerail database, attach to repositories per folder, and run as code rules or conversation rules.

- **Rerail database** (`$RERAIL_HOME/rerail.sqlite`): the source of truth for rule configuration. There are no rule files in the working tree.
- **Attachments** add rule packs, By Rerail rules and custom rules kept on this computer to a repository, per folder.
- **Rule settings** turn rules or packs on or off and set their mode, for the repository or one checkout.
- **Code rule**: a path scope plus clauses the native engine evaluates against source.
- **Conversation rule** ([internal testing](../README.md#internal-testing); experimental, checked only while `RERAIL_EXPERIMENTAL_CONVERSATION_RULES=1`): a standing semantic query over one event source and boundary. Its reference describes what to detect; its action, the context to deliver.

Each file is judged by the checkout that owns it; conversation rules come from the folder the session started in. See [Rule scoping](rule-scoping.md).

<details>
<summary>More settings, and when changes apply</summary>

Rule settings also choose whether linters' suppression comments (`eslint-disable`, `noqa`, ...) silence a rule, and can set a By Rerail code rule's option values.

Changes made through the daemon, dashboard or MCP apply on the next event or tool call. OMP and Pi load conversation rules at session start and re-read configuration before every ingested event. Every runtime compiles code rules into the kernel and re-reads them before each audit. The Rust kernel only loads and evaluates what the database hands it.

</details>

### Where rules come from

The package ships no rules. Each rule is one of:

- **By Rerail**: from a Rerail rule pack, an npm package (`@neralabs/rerail-pack-<id>`) installed into `$RERAIL_HOME/packs`.
- **By its publisher** (`By @acme`): from a third party's pack (`rerail-pack-<id>` or `@<scope>/rerail-pack-<id>`), not reviewed by Rerail.
- **Custom rules**: on this computer, stored once per machine in the library; or in the repo, in the repository's own `.rerail/rules` folder ([a repository's own rules](rule-packs.md#a-repositorys-own-rules)).

`rerail rules move [--repo <dir>] [--rule <id>] [--remove-local [--force]] [--all] [--no-prompt]` writes custom rules kept on this computer into a checkout's `.rerail/rules/` folder (keeping the local copy as a fallback for other branches; matching local copies auto-retire once on the default branch, or `--remove-local` removes them); edited copies of By Rerail rules stay on this computer until `.rerail` holds rule settings. At the `--all` prompt, Enter skips a checkout if Git cannot locate it or cannot report uncommitted changes or an operation in progress. You can still choose `1` to write there. When a moved JSON code rule uses an unsupported language feature, `rules move` gives the compiler's reason on stderr and keeps stdout and the exit status unchanged. `rerail rules export` writes the library, all repository configuration and each repository's own `.rerail/rules/` files from its main checkouts on this computer, committed or not, to `$RERAIL_HOME/rules.json` (or `--output <file>`), naming each such file that does not load; `rerail rules import <file>` loads it back, writing a repository's own rules into its main checkout's `.rerail/rules/` (or keeping them on this computer where it has none); it is a person's command, refused in a coding agent's session.

<details>
<summary>Pack rules, edited copies and backups</summary>

A third party's pack installs into `$RERAIL_HOME/packs` too. Pack rules are read from the installed packs, never copied into the database. They run only where a repository adds the rule or a pack that holds it.

Editing a By Rerail rule stores a copy in the library, added where the original was. The original switches off there when the copy is added. From a terminal or any coding agent, `rerail rules show <id>` prints the rule as a draft, and `rerail rules add` of a draft that keeps its id stores the copy ([Testing and adding a rule draft](#testing-and-adding-a-rule-draft)).

`rerail update` first copies the whole database to `$RERAIL_HOME/rerail.sqlite.pre-update`. `rerail reset` never touches rules.

</details>

### Packs

A **rule pack** (`packs/<id>/`, [pack format](pack-format.md)) holds rule documents in `rules/` and a `pack.json`, but no code. Set-up recommends the packs that fit; `rerail packs list`, `add`, `remove`, `update` and `recommend` manage them afterwards. `rerail packs recommend [--repo <dir>]` reads the repository it runs in, or the one `--repo` names; like set-up it refuses your home folder (`--repo ~` included) and reads nothing there, so run it inside a repository. `rerail packs calibrate [--repo <dir>] [--dry-run] [--json]` reads the repository's own lint config again, as set-up does, and updates the settings it gave the repository's packs: a setting you made yourself stays ([rule scoping](rule-scoping.md#the-repositorys-own-lint-config)). See [Rule packs](rule-packs.md).

A repository can list the packs it runs in `.rerail/rerail.json` (or the earlier `.rerail/packs.json`; [rule packs declared in the repository](repository-packs.md)). `rerail config check [--json] [--rules-ref <ref>] [--no-rules] [--repo <dir>]` says whether that configuration is valid, as a scan reads it: both files, the folders they name, and the repository's own rule files (`.rerail/rules/` and every `path` pack) loaded with the engine; `--no-rules` checks the files alone. It exits 0 when valid and 1 when not, installs nothing, and opens neither the database nor the daemon, so it runs before Rerail is set up; `--json` prints a `rerail.config/1` document ([checking the configuration](repository-packs.md#checking-the-configuration)). `rerail config migrate` moves `.rerail/packs.json`'s entries into `.rerail/rerail.json` and removes it, writing nothing unless the result is valid.

`core` is the oldest Rerail that reads this file; older ones refuse it instead of misreading it. The file can name a release `channel` (`latest`, `next` or `canary`), and list packs without a `version` that follow it; a file that names none takes `--channel` or `RERAIL_CHANNEL`, else `latest`. `rerail config resolve [--json] [--rules-ref <ref>] [--repo <dir>] [--channel <channel>]` prints the exact core and pack versions the configuration resolves to (`rerail.resolve/1`). `rerail config install [--prefix <dir>] [--json]`, with the same options, installs them into `<dir>` (default: a folder of the Rerail home's own for the repository) and prints the installed `rerail` ([resolving and installing](repository-packs.md#resolving-and-installing)). To install what a repository's file names:

```sh
npx -y @neralabs/rerail@canary config install
```

It becomes `@latest` once Rerail 0.3.3 is on `latest`.

<details>
<summary>How matching works, and your own packs</summary>

`pack.json` lists each rule's document, title and group, and a match definition saying which repositories the pack fits: file globs, or dependencies in `package.json`, `requirements*.txt`, `pyproject.toml` or `composer.json`.

Set-up fetches every Rerail pack from npm and matches each against the repository locally, with no model. It installs only the packs you confirm, at the versions shown.

For your own conventions, name a pack's `package.json` `rerail-pack-<id>` or `@<scope>/rerail-pack-<id>` and install it with `rerail packs add <folder>`. Rerail's packs use the `@neralabs` scope and win any pack id or rule id clash.

</details>

### Rule documents

A code rule is a `rerail.policy/v1` document: a path `scope` plus regex or AST clauses (and `relational` ones, in [internal testing](internal-testing.md)), each with the violation it reports. The [code-rule DSL reference](code-rule-dsl-reference.html) documents every construct; [Tool-call rules](tool-call-rules.md) covers tool calls.

A conversation rule file:

```json
{
  "version": 1,
  "rules": [
    {
      "id": "persisted-session-events",
      "mode": "steer",
      "reference": "Changing persisted session events, replay, or branch restoration",
      "match": {
        "operator": "gte",
        "threshold": 0.82
      },
      "sample": {
        "source": "assistant-text",
        "boundary": "sentence",
        "minimumTokens": 3
      },
      "action": {
        "content": "Preserve replay idempotency and verify restoration from an interrupted turn."
      },
      "repeat": {
        "mode": "after-gap",
        "gapTurns": 3
      }
    }
  ]
}
```

<details>
<summary>Field values</summary>

| Field | Values |
| --- | --- |
| `match.operator` | `gte` (semantic similarity), `lte` (dissimilarity) |
| `match.threshold` | `-1` through `1`, inclusive |
| `sample.source` (event source) | `assistant-text`, `user-input`, `tool:<tool-name>` |
| `sample.boundary` (inspection boundary) | `sentence`, `message`, `turn`, `tool-call` |
| `repeat` | `once`, `always`, `{ "mode": "after-gap", "gapTurns": 3 }` |

A turn, for `sample.boundary: "turn"` and `gapTurns`, is counted at each turn end Rerail records. In OMP and Pi that is each model call. In Claude Code and Codex it is each `Stop`, including one after a Stop hook kept the turn going, with one limit: two or more such `Stop`s of the same turn that end on the same final message (or on none) count as one turn end. Neither agent numbers its `Stop`s, so the final message is all that tells a new `Stop` from the same one delivered twice. The turn-end check of code rules runs at every `Stop` either way.

</details>

Every rule, conversation or code, needs a `mode`:

- **`log`** records a match for review; no guidance.
- **`steer`** sends the rule's guidance to the agent.
- **`block`** ([internal testing](../README.md#internal-testing)) steers until block enforcement lands. Setting it is experimental: a write that sets it is refused unless `RERAIL_EXPERIMENTAL_BLOCK_MODE=1`; a rule already on Block keeps it, and an edit may write it back on Block.

<details>
<summary>How Block reports that it steers</summary>

A `block` rule is stored and reported as `block` but delivered exactly like `steer`. Whatever puts a rule on `block` says so. `rerail rules add` and `rerail rules import` print that Block does not block in this release. `library_rules_upsert`, `repository_settings_set` and `repository_attachments_set` return a `note`. The dashboard shows `Block (steers for now)`.

</details>

Start small, from real incidents, repeated review feedback and key architectural decisions. A rule should give a specific action or invariant, not generic advice.

Good:

> This touches persisted session events. Preserve replay idempotency and verify restoration from an interrupted turn.

Weak:

> Remember to consider edge cases and write tests.

## Rerail database

One SQLite file per Rerail home holds all rule configuration, your rules and the machine's execution history.

A change you make to rules or settings, with the `rerail` command or in the dashboard, is on the disk before Rerail says it is made. History is written without waiting for the disk at each write, and the daemon syncs it to the disk about every 5 s while writes wait; a sync that fails is said once in `daemon.log` and tried again every 5 s. When only Rerail stops, however it stops, nothing is lost and the file is never damaged. A power cut or an operating system crash can take about the last 5 s of history, more while the disk is too busy to finish a sync. The next start closes the checks that history left running, and a session's next open records which of its events went, how many and when (the dashboard's session timeline and `sessions_get`'s `gaps.lostEvents` count them); neither brings back what they held.

The file is `$RERAIL_HOME/rerail.sqlite` (`~/.rerail/rerail.sqlite` when `RERAIL_HOME` is unset). Its main tables:

- **Rule configuration**: `repositories`, `checkouts`, `rule_attachments`, `rule_settings`, `library_rules` and bookkeeping tables ([Rule scoping](rule-scoping.md)). A library rule written in `.rerail` is stored as its text; Rerail writes it out under `created-rules/` beside the file for the `.rerail` runner.
- **`sessions`**: one row per harness session.
- **`events`**: the append-only transcript.
- **`work_links`**: references from a session to branches, pull requests or issues.
- **`steer_feedback`**: agents' reasons for not following steers ([Steer feedback](#steer-feedback)).
- **`audits`**: every rules run over a session, live or re-run.

<details>
<summary>Schema, access and columns</summary>

Harness adapters, runtimes and the daemon open the file from Node via `drizzle-orm/better-sqlite3`. The OMP extension runs in OMP's Bun-based host and never opens SQLite; it uses the daemon's native-session IPC.

The schema is [Drizzle](https://orm.drizzle.team) tables in `src/engine/storage/schema.ts`. `npm run generate:schema` renders it to the committed `src/engine/storage/schema-sql.generated.ts` (`RERAIL_SCHEMA_STATEMENTS`). `openRerailDatabase` applies it to a fresh file; `test/engine/catalog/rule-store.test.ts` checks it for drift.

- `sessions`: `host`, `cwd`, `repository_id`, `started_at`, `ended_at`. `repository_id`, the checkout's repository key, attributes history to a repository.
- `events`: `kind`, `observed_at`, `payload_json` (`{"encoding":"node:v8"}` when not JSON-representable) and `payload_v8`, a `node:v8` copy written with every payload. Reads use `payload_json`; `rerail scrub` reads the copy first.
- `work_links`: `kind` (such as `git-branch`, `github-pr`, `linear-issue`), `reference`, optional `url`, stored with its secrets redacted (a password as `[redacted:url-password:<6 hex>]`). No foreign key, so links can precede the session row.
- `steer_feedback`: local only; no foreign key.
- `audits`: scope (`repository`, `touched-files`, `ai-output`), independent run mode (`steer`, `log`), session, paths, source revision, timestamps, violations and execution failures. Terminal records are immutable. Closing or reopening a session interrupts unfinished audits, keeping partial results.

</details>

### History across repositories

The daemon serves every repository on the machine; a coding agent on `/mcp` sees only its own repository ([Run](#run)).

<details>
<summary>Filters and code-rule paths</summary>

Listings (sessions, audits, violations, repository audits, rule activity) take an optional `repository` key or alias, else cover everything. A session id is found wherever it was recorded.

Code-rule path filters (`scope.include`, `scope.exclude`; exclusions win) apply to all three audit scopes in either run mode. Paths are relative to the session's `cwd`.

</details>

### Reset, scrub and seed

- **`rerail reset`** deletes the current repository's history across all its worktrees. Rules and settings stay.
- **`rerail scrub`** redacts secrets earlier versions stored, with the scrubber Rerail now runs on the same writes (`src/engine/secret-scrub.ts`), and removes the rule child folders a stopped Rerail process left.
- **`rerail seed`** idempotently adds mock data for MCP and UI work.

<details>
<summary>What each command touches</summary>

`rerail reset` deletes, in one transaction, ended sessions and all events, work links, steer feedback, audits, audit requests and repository audits. Rules, other repositories, audit settings and presentation preferences stay. The file is never unlinked, so open handles are unaffected. A running session keeps its row, minus earlier events, and keeps recording.

`rerail scrub` covers:

- **Database**: event payloads, audit findings (every text under any key, the message, captured variables and fix text among them, but what identifies a finding: its id, rule, clause, code, mode, path and span, and a failure's stage and why its file was blind), audit errors, work-link URLs and the reasons of `rerail feedback` notes, in batches, then `VACUUM` in place as `rerail reset` does. An event payload whose stored text is no JSON, or an audit's failures or a result page's list that does not read (no JSON, or no list of objects), as a damaged file or a hand edit leaves it, is scrubbed as text, a list that is JSON string by string first. An event payload's text or a findings list that holds a member under the first of two equal keys, which only a hand edit makes, is written again from the value it reads as. The command names each such list. A list whose item lacks its message or fix text is scrubbed as any other and stays JSON. An audit's own violations list that does not read is left as it is, since a text written there must be JSON where the violation history reads it: the command names that audit and the `sqlite3` delete that removes it, and exits 1 until it is deleted.
  - If `rerail scrub` cannot decode an event's `payload_v8`, it continues and reports how many of those copies it rebuilt and how many it removed. When `payload_json` is JSON, it rebuilds the copy from the scrubbed text, even if the text needed no redaction. When the text is not JSON, it scrubs it as plain text and sets `payload_v8` to `NULL`, as it does for the `{"encoding":"node:v8"}` placeholder: the binary copy was the only readable record of the payload, so removing it loses that payload.
  - If a row fails to scrub, the command reports the failure, continues with the next row and exits 1. A failure that ends the transaction stops that database instead.
- **Ledgers**: each checkout's `.rerail/sessions/*/events.jsonl` and `watermarks.jsonl`. Scrub checks for copies of ledgers and held steers anywhere under `.rerail/sessions/`, including directly in that folder. It names each copy it rewrites. It skips links and hook locks. It treats a complete line that is not JSON as plain text. A session can append only to its original files. Scrub leaves an unfinished last line there alone; if the fragment may hold a secret, it names the file and exits 1. In a copy it checks the last entry even without a final newline. Every text of each JSON line is scrubbed, under any key, as a session now writes the line: sample text, delivery content, the steers and findings a session still owes after its memory was freed or its daemon stopped, and a key a damaged file renamed or a hand edit added. What a session opened again reads back stays as written, as what identifies a stored finding does: the ids it finds a line's event, tool call, subagent, rule or steer by (a steer's session, subagent, tool call, rules and conflict among them), a sample's source, id and revision and the owner, session and fields a rule selects it by, the files and folder a code-rule call names and its preimages' paths, and the files a steer or finding the session owes names, what identifies the finding (its span as the six numbers a session reads) and its rule's pack, so a file or an id that holds a token-shaped string keeps it there. A secret-holding preimage becomes its SHA-256 and size. A conversation rule stays as made, with its operation and whether it replaces a rule, and a rule's removal keeps the ids it removes; the rest of its mutation and line is scrubbed. A watermark keeps its assignment's id, the source, id and revision of what it marks, and its namespace, key and owner as written; its value and provenance are scrubbed. A line that holds a member under the first of two equal keys, which only a hand edit makes, is written again from the value it reads as, whatever that member holds and however it spells it.
- **Held steers**: in `.rerail/sessions/<host>-pending/`, `rerail scrub` takes the hook's session lock for files named by session digest. It checks copies without a hook lock even when you copied the whole folder. It names temporary replacements a hook may still be writing and leaves them for a later run. If the process holding the recorded pid started after the last write, scrub checks the file now. Where Rerail cannot read when that process started, no later run can tell either: scrub names the file, exits 1 and asks you to delete it when no coding agent is running. It covers each held steers file (`*.json`) and each file a hook keeps beside it (Cursor's cloud start, open tool calls and transcript mark, Codex's waiting patch calls), every text as a hook now writes it, under any key, and every text of a file a hand edit left holding JSON of another shape, which a hook drops unread. What a hook reads back stays as written: a held steer's ids, as a ledger keeps them, a call's id and the digest of its tool and input, and the transcript's path and the agent's last reply, which Cursor keeps in its own transcript. A file that holds a member under the first of two equal keys is written again from the value it reads as, whatever that member holds; if a held record is not JSON, scrub leaves it as it is, names the file and exits 1. Delete the damaged file to remove what it holds. Retrying alone cannot fix it.
- **Logs**: `daemon.log` and both parts of the hook failure log, `hook-failures.jsonl` and `hook-failures.jsonl.1`. Rerail keeps the event, host, session, version and time. On write and on scrub it checks every other field for secrets, including the reason and agent string. As with ledgers, scrub treats complete non-JSON lines in the hook log as text, and names the live part, `hook-failures.jsonl`, and exits 1 when its unfinished last line may hold a secret. No hook appends to `hook-failures.jsonl.1`, so scrub treats its last line as complete even without a newline.
- **Rule child folders**: each folder in `rr/` in the Rerail home whose Rerail process is gone, which holds copies of source and findings from a `.rerail` run (the next daemon start removes them too). One a running process still uses is named and left; it goes when that process's child ends.

Ledgers and logs are rewritten in place, never shrunk or written past the end last read, so concurrent appends survive. Shorter text is space-padded. Longer text first reserves room with a line such as `{"rerail-scrub-reserve":"    "}`. A later pass drops the padding if there is another line to keep. Only the exact form that scrub writes counts as padding: one key, only ASCII spaces in the value, and no extra whitespace. If a rewrite would give a record that form, scrub adds a space after the opening brace so a later pass keeps it. Violation identity (clause, path, span, code) is unchanged.

If scrub cannot list a folder, it names the folder and checks the paths it knows from the database. Other sessions and copies there can remain. If a step fails because a lock is busy or the disk is full, scrub reports it, runs the rest and exits 1. `rerail reset` also exits 1, history already deleted, if its rewrite fails or another reader holds the WAL. For a busy lock, a full disk or a reader holding the WAL, retry after the cause clears. If SQLite reports damage during scrub or while either command erases old pages, follow the recovery steps the command prints instead. Re-running a complete scrub changes nothing.

`rerail seed` adds three code rules covering `forbid` with regex, ast and llm clauses, and two conversation rules (one off). They go into the library and the current repository (set up if needed). It also adds a session with events and two work links, attributed to that repository.

</details>

### Steer feedback

An agent that won't follow a steer tells the user why in one line and records it with `rerail feedback`.

```sh
rerail feedback <rule-id> <reason>       # keep the note on this computer
rerail feedback list [--rule <rule-id>]  # print the notes, oldest first, to attach to an issue
```

Rerail sends notes nowhere. To share them with Nera, attach `rerail feedback list --rule <rule-id>` output to a [Rule misfire](https://github.com/neralabs/rerail/issues/new?template=2-rule-misfire.yml) issue. Read the reasons first: each is the agent's own sentence about its work.

The dashboard's History by session shows each note on the steer it answers: the card reads Declined beside Steered, with the agent's reason, and the session's row and header count declined steers. A note keeps no audit, so it goes on the last steer of its rule that reached the agent before the note: the latest audit in the note's session that steered the rule and had finished when that steer reached the agent. A check still running then, or finished after it, does not take the note. Where no steer receipt names the rule (an older Rerail's name none), the note's own time stands in for that steer's. A steer with no note is not shown as followed: an agent can decline without recording why.

A card reads Steered, and the session's row and header count it as steered, only when a steer of its rule reached the agent after its check finished, as the session's own Steered count reads the receipts in its ledger, or when a note declined its steer. A card on Steer with no such steer reads Not sent: Rerail dropped its steer (a newer edit of its file, or the session's end, drops a steer still waiting to be sent) or has yet to send it. A receipt keeps no audit either, and one answer can carry the steers of several checks, so a receipt counts for every audit in its session that steered the rule and finished before it: a steer that a newer edit of its file dropped still reads Steered when a later steer of the same rule reached the agent.

History by rule counts each of a rule's violations in one of four outcomes: Log only (seen on Log only, so the agent was not told), Steered (sent to the agent: a steer of its rule reached the agent after its check finished), Not sent (on Steer, but none did, or seen by the repository's own check with no session), or Declined (a steer a note answered). A declined violation counts as Declined only. Its All · Log only · Steered · Declined chips rank the rules by one outcome, each rule's row says in red how many it had declined, and each violation shows its outcome, a declined one with the agent's reasons. A violation is the rule broken at one place (path, clause, code and span) in one file in one checkout, as [decision 0793](final-shape/decisions/0793-what-one-violation-is.md) defines it, so a rule's count is the number of rows in its list. Checking the place again, by an agent's check or a check of a change no agent explains, adds no violation, nor does reporting it to more sessions: its row says how many checks found it ("found 3 times"). The same file in two worktrees is two violations, and so is the rule broken at two spans of one file; an edit that moves a violation's span counts it again. A violation steered more than once lists each steer with its time, and the agent's reasons under a declined one ("Steered 2× · declined 1×"). It reads Declined if any steer was declined, else Steered if any reached the agent, else Not sent, and Log only when every check saw it on Log only. Each row names the checkout or worktree its check ran in ("in fix-login"; the full path on hover), so two rows of the same file and line say where each was found.

A session's row in History by session and in Recent sessions counts the session's violations the same way, each once, so the surfaces agree. Steers are events, not violations: the Overview's Steers tile counts the steers that reached your coding agents in the range, as their status lines count them, for the violations they were about, and a session's row says how many steers reached its agent. One violation steered at three edits is three steers; one steer names one rule and covers every violation of it that one check found, so either figure can be the larger. A violation can be shared: when edits from more than one agent were in the change it was found in, each agent is steered for it. It then counts in each of those sessions, reads Shared there with the other sessions named on hover, and counts once in the rule's figures, Steered when a steer reached any of those agents. The Overview's Most violations lists the rules in the repository; when rules taken out since have violations in range, its note says how many, and History by rule lists them.

The outcome chip also filters the selected rule's detail. The summary and Load more count only matching violations, each once. Use the Unattributed link to see those violations on their own, then return to the chip's list.

<details>
<summary>What is recorded and printed</summary>

A steer asks the coding agent to fix the problem, or tell the user in one line why not and record it: `rerail feedback <rule-id> '<that line>'`. A line containing `'` goes on stdin: `rerail feedback <rule-id> - <<'LINE'`. The id appears in the command only if a shell reads it as one word. On Windows the line always goes on stdin. Git Bash gets `echo '<that line>' | rerail feedback <rule-id> -`: it runs the `rerail` sh launcher, never `rerail.cmd`, and as the launcher starts node it rewrites an argument that starts with `/` into a Windows path. Codex and Cursor, which run PowerShell there, where `rerail` is `rerail.cmd` and cmd.exe would split its arguments at a `&` or `|`, get three lines: `$OutputEncoding = [Text.UTF8Encoding]::new(); @'`, a space and the line, then `'@ | rerail feedback <rule-id> -`. PowerShell reads nothing inside the here-string (`@'` … `'@`), so no quote in the line ends it early, though PowerShell reads `'`, `‘`, `’`, `‚` and `‛` all as single quotes; the space keeps a line that starts with a quote and `@` from closing it, and the first line has Windows PowerShell 5.1 pipe UTF-8, where it pipes ASCII unless told otherwise.

Notes go to `steer_feedback` with the rule's pack and version, repository, coding agent, steered session (from `RERAIL_SESSION_ID` or `CODEX_THREAD_ID`, else the session last steered for the rule in this checkout) and Rerail version, for tuning rules that get pushback. Ids or reasons with control or invisible characters (bidi override, zero-width space) are refused. A secret in a reason is redacted before the note is stored, as in the other writes the [threat model](threat-model.md#t6-secrets-at-rest) lists, and `rerail scrub` redacts the reasons earlier versions stored.

Each listed note shows time, rule id, `<pack>@<version>` (`own rule` if none), coding agent, Rerail version and reason; never session or repository.

</details>

## Install

This section is the install guide, for you or for the coding agent you ask to install Rerail.

In the repository you want Rerail in, run:

```sh
npx @neralabs/rerail setup
```

That needs Node.js 24 or newer; `npx` comes with Node. Check with `node --version`: `command not found` means Node is not installed, so set-up cannot start to say so. Install it from [nodejs.org](https://nodejs.org) or with Homebrew (`brew install node`), nvm, fnm or Volta, then run the command in a new terminal.

From a Rerail checkout, `just rerail` does the same. For another repository, answer "Scan a different repo…" or pass `--repo ~/code/your-repo`.

- **What it does.** Installs into `~/.rerail` without admin rights, proposes rule packs, and on your yes starts Rerail and connects your coding agents. Rerail starts in your next new session.
- **In a terminal**: ↑/↓ and Enter, or type the number.
- **From a coding agent**: give it this section. It runs `npx @neralabs/rerail setup --relay` and asks you each question.
- **If your coding agent can't install it, run the same line in a terminal.**
- **If something goes wrong**, see [Troubleshooting](troubleshooting.md) and [Supported and not supported](installation.md#supported-and-not-supported).

<details>
<summary>Set-up choices and relay mode</summary>

Set-up turns nothing on by itself. It asks before reading the repository and gives a reason for each pack. On your yes it starts Rerail in every checkout you haven't stopped on its own. It connects the coding agents it finds (Claude Code, Cursor, Codex, OMP, Pi), or those you name, and ends with a short summary and a dashboard link.

- **Before the scan**: this repo, another, or pick packs yourself (no code read; none is fine).
- **After the scan**: start, change packs, or not now (nothing installed or turned on).
- **Outside a repository**: it asks which folder; or skip and type `/rerail-start` later in a session in any repository.

With `--relay`, set-up prints each question for the coding agent to ask you verbatim, with the command per answer (`rerail setup --relay --answer … --repo … --agents …`), even where the agent has a terminal. The agent waits for your reply and runs the command for your answer. Without `--relay`, set-up does this whenever there is no terminal.

[Supported and not supported](installation.md#supported-and-not-supported) lists the operating systems, Node versions, shells and coding agents Rerail runs with, and those it doesn't.

</details>

Prerequisites (set-up checks them before changing anything, and says what to do, except a missing Node, which stops `npx` before set-up starts):

- Node.js 24 or newer.
- Git on your `PATH`.
- macOS (arm64, x64), Linux with glibc 2.28 or newer (arm64, x64), or Windows MSVC (arm64, x64). Not Alpine or other musl Linux.
- [npmjs](https://www.npmjs.com/), Rerail's only registry; no npm account needed.

<details>
<summary>Why these prerequisites</summary>

- Rerail reads every repository through Git. It skips a `git` inside the repository or `node_modules`, so a repository's `bin/` can't shadow it. With none on `PATH`, it falls back to the usual install locations.
- Linux needs glibc 2.28 because Node 24 does. Each supported target has a prebuilt engine package, installed with Rerail; nothing is compiled on your machine.
- The package is public, so npm needs no login.

</details>

### What set-up installs

`setup` installs under `~/.rerail/versions/<version>`, points `~/.rerail/current` and the launcher `~/.rerail/bin/rerail` at it, and adds `~/.rerail/bin` to `PATH`.

- `rerail setup [--answer <answer>] [--allow-sessions] [--repo <dir>] [--agents omp,pi,claude-code,codex,cursor|none] [--packs <id@version,…>] [--port <n>] [--json] [--relay] [--powershell]` takes the answers as arguments. With `--powershell` each answer command is written for PowerShell (`& '<node>' '<rerail home>\current\dist\cli\cli.js' setup ...`), every value PowerShell would read in single quotes (`--packs 'typescript@0.1.1,complexity@0.1.1'`, which it would otherwise split at the comma), and carries `--powershell` on; Codex's and Cursor's `/rerail-start` pass it on Windows, where they run PowerShell. Without it the answers are written for a POSIX shell, Git Bash on Windows, where Claude Code runs them, starting with the sh launcher `rerail`. No answer runs `rerail.cmd`, since cmd.exe would read its arguments again: a `&` in a folder name would end the command there.
- `rerail setup --allow-sessions` agrees to session reading without using up `--answer`, so a script sets a repository up in one run: `npx -y @neralabs/rerail@latest setup --agents cursor --repo "$PWD" --allow-sessions --answer pick-myself --packs react@0.1.12,rerail-pack-team@0.1.0`. A run with it that stops at a question exits 1 and says which flags answer it; it can't go with `--answer allow` or `--answer decline` ([Set-up in one command](how-setup-works.md#set-up-in-one-command)).
- `rerail setup --agents none` and `rerail start --agents none` set a repository up and start it, and leave every coding agent's config as it is; the summary says how to connect one later (`rerail install --agents <list>`).
- `rerail install --agents <list> [--dry-run]` only connects coding agents.
- `rerail install --remove` removes Rerail, asking first whether to keep your data or remove everything.
- `rerail install --remove --keep-data` removes Rerail and keeps `rerail.sqlite` and its settings in the Rerail home, without asking.
- `rerail install --remove --delete-data` removes Rerail and deletes its data, backups and home, without asking.

<details>
<summary>Launcher, PATH and removal details</summary>

On Windows the launcher is `rerail.cmd`, plus `rerail` for Git Bash. The `PATH` entry is a marked block in your shell startup file, or the Windows user `Path`; `RERAIL_MODIFY_PATH=0` leaves `PATH` to you. `rerail update` adds it where an older set-up didn't. `rerail update` shells out to `npm` with your `~/.npmrc`.

`rerail install --remove` asks at a terminal whether to keep your data (`--keep-data`) or remove everything (`--delete-data`); where nobody can be asked and neither flag is given, it keeps the data. It disconnects every coding agent, takes Rerail off `PATH` and stops the daemon. Keeping your data, it leaves `rerail.sqlite` and Rerail's settings in the Rerail home, where set-up run again opens them. Then it deletes `current`, the launcher, every version, the rule packs and the content cache (`~/.cache/rerail`; on Windows `%USERPROFILE%\AppData\Local\rerail`, and the `~/.cache/rerail` an earlier release used there), naming each.

`rerail install --remove --delete-data` deletes the data instead of keeping it, then deletes the rest of the Rerail home. [What each removal leaves behind](how-setup-works.md#what-each-removal-leaves-behind) lists what stays after each.

</details>

[Installing Rerail](installation.md) is the short guide; [How set-up works](how-setup-works.md) details each step, removal and the managed layout.

### Commands in each coding agent

Every coding agent gets the same commands ([command reference](#command-reference)). Restart the coding agent after installing or rebuilding.

- **OMP and Pi** register them natively.
- **Claude Code and Cursor** get user-level command files in `~/.claude/commands/` and `~/.cursor/commands/`.
- **Codex** gets one skill per command in `~/.codex/skills/<name>/SKILL.md`, invoked as `$rerail`, `$rerail-manage`, `$rerail-start`, and so on.

`/rerail-start` covers the current checkout and the worktrees that follow it; `/rerail-stop` stops them and detaches the runtime immediately.

Settings, audits, status, version, update checks and reset are `rerail` CLI commands. See [Scan and settings controls](#scan-and-settings-controls) for targeting and coding-agent differences.

<details>
<summary>Registration details</summary>

From the main checkout, `/rerail-start` covers every linked worktree without its own setting. Claude Code and Cursor command files come from `rerail install` or `rerail setup` and are removed by `rerail install --remove`. The CLI commands are `rerail settings`, `rerail scan`, `rerail status`, `rerail version`, `rerail update check` and `rerail reset`.

Registration removes Rerail's own files under retired names (`/rerail-session`; `/rerail-ui` and `/rerail-rage-quit`, now `/rerail-manage` and `/rerail-uninstall`). `rerail update` re-registers connected agents (`rerail install --refresh`); a coding agent never connected stays untouched. Generated files are replaced without a `.bak`; a same-named file Rerail didn't write is backed up first.

</details>

### Native targets and host entrypoints

Native targets: macOS arm64 and x64; Linux glibc arm64 and x64, built against glibc 2.17; Windows arm64 and x64 (MSVC).

OMP and Pi run Rerail inside their extension host; Claude Code, Codex and Cursor hooks send events to the daemon.

<details>
<summary>Entrypoints and event paths</summary>

- **OMP**: `dist/hosts/omp/default-extension.js`, in the package's `omp` manifest.
- **Pi**: `dist/hosts/pi/pi-extension.js`, in the `pi` manifest; loadable with `pi -e`.
- **Persistent event stream**: `dist/harness/event-stream.js` or `rerail events` ([internal testing](../README.md#internal-testing); experimental: `rerail events` refuses unless `RERAIL_EXPERIMENTAL_EVENT_STREAM=1`, while `dist/harness/event-stream.js` is not gated).
- **Claude Code and Codex**: `createClaudeEventHandler(...)` and `createCodexEventHandler(...)` for harness-owned hook registration.
- **Cursor**: `.cursor-plugin/plugin.json`, backed by `dist/hosts/cursor/cursor-hook.js`.

Lifecycle ingestion is not an MCP tool surface. OMP and Pi send each session's events to the daemon, which runs its `RerailRuntime`; only a Pi session of a build from a checkout runs one in process. Claude Code, Codex and Cursor hooks send normalized events to the daemon's resident kernel over an owner-only Unix socket or local Windows named pipe, so policy state outlives each hook process. Persistent integrations can use the newline-delimited `RERAIL-EVENTS/1` stream. In an installed Rerail it hands each event to the daemon as hooks do: only a session's start waits for a daemon to start, and any other event that finds none running is answered at once while a start is launched in the background for the next one. An event it could not record goes to the hook failure log that `rerail status` reads, as a hook's does. One no daemon took is answered with the error code `internal-error`; a frame the stream cannot read, with `invalid-event`; an event of a session that has not started or has ended, with `inactive-session`, in an installed Rerail as in a build from a checkout. All share one event runtime, cosine registry and executable-policy bridge.

</details>

## Activate

Activation binds a machine to a signed customer profile; it is in [internal testing](../README.md#internal-testing), and experimental: `activate`, `activation request`, `profile select` and `--profile` refuse unless `RERAIL_EXPERIMENTAL_ACTIVATION_PROFILES=1`. `profile status` and `profile remove` work either way, and a profile stored earlier still restricts `rerail update` and `rerail events`.

```sh
rerail --profile acme activate \
  --code <one-use-code> \
  --activation-url https://activation.example.com \
  --trust-root ./activation-roots.json

rerail --profile acme profile status
```

For an air-gapped machine:

```sh
rerail --profile acme activation request \
  --deployment acme-airgap \
  --output activation-request.json

rerail --profile acme activate \
  --file acme-profile.jws \
  --trust-root ./activation-roots.json
```

The trust-root file must arrive through an authenticated channel independent of the profile. Device private keys and returned credentials go to macOS Keychain, Linux Secret Service or Windows Credential Manager. The signed profile selects the customer control plane and limits automatic updates to its authorized npm dist-tag.

## Update

Updates are explicit: Rerail never installs on its own. Once a day the daemon of an installed Rerail asks npm for the
version under the `latest` dist-tag and keeps the answer in `update-check.json` in the Rerail home. A release
candidate under `next` is still in QA and is never recommended. `/healthz` reports the answer as `update`, and the
dashboard shows "Update available" while a bare `rerail update` would change something: the version is newer than the
daemon's, or, on a computer that updates from `next` or `beta`, it is the daemon's own version, promoted to `latest`.
The daemon asks on every channel. On `next` or `beta`, and for any version with a prerelease part (`0.3.0-next.1`), the
top bar and Settings say "Pre-release" beside the version. A failed ask keeps the last answer, logs one line to `daemon.log` and is
tried again a day later; a restarted daemon asks only once that day has passed. Unless you add a remote or turn Merge
Assist on (internal testing), it is the only request Rerail makes on its own, apart from an npm rebuild of the SQLite binding when it fails to load ([privacy](privacy.md)). `RERAIL_UPDATE_CHECK=0` (or `false`) set for the daemon turns it off. A daemon run from a checkout never
checks, and neither does one while its home holds a signed customer profile (internal testing), which limits updates
to its own dist-tag. The daemon runs npm with the Node it runs under first on `PATH`, so a daemon started with an agent's shorter `PATH` still reaches the npm installed beside that Node.

```sh
rerail version            # the installed version
rerail update status      # active and previous versions, channel, last check
rerail update check       # resolve latest (or --channel <tag>) without installing
rerail update             # install and activate a newer version from latest
rerail update --channel next   # the same from another dist-tag (next: release candidates)
```

In a repository whose `.rerail/rerail.json` names a `channel`, `rerail update` and `rerail packs update` update on that channel (decision 0807 §2, [resolving and installing](repository-packs.md#resolving-and-installing)); under a signed profile, its channel instead.

`rerail update` backs up the database, installs and validates the new version, activates it, and re-registers your connected coding agents. Without a channel from the file, `--channel` or `RERAIL_CHANNEL` it always installs from `latest`, even on a computer that `--channel next` moved to `next`, and moves that computer back to `latest` once `latest` has its version or a newer one. A `next` build `latest` has not reached stays, with its channel, and the update says so; it never moves a version back. It names each step on stderr as it starts, and ends by updating each installed rule pack to the newest version that fits the active core.

<details>
<summary>Update steps and failures</summary>

`rerail events`, hooks and the daemon run only the active version. `rerail update`:

1. Copies the database to `$RERAIL_HOME/rerail.sqlite.pre-update` for manual restore ([Database compatibility](how-setup-works.md#database-compatibility)).
2. Installs the version under `latest`, or the `--channel` dist-tag, under `~/.rerail/versions`.
3. Validates its native runtime and event stream.
4. Activates it atomically for new harness sessions; `rerail update status` names the replaced version.
5. Updated or not, re-registers every connected coding agent (`rerail install --refresh`, which also runs on its own), adding new commands, skills and hooks and removing retired ones. A coding agent never connected is left alone. A daemon still running another version restarts on the active one, on the same port ([how updates hand over](how-setup-works.md#one-main-instance)).
6. Updated or not, once the refresh succeeds, the active version runs `rerail packs update`: each installed rule pack moves to the newest version up to the channel's that the active core accepts by its core range (up to `next`'s for a pack the channel has no version of, which is where set-up installs it from; its line says `(from next)`), so the active core's engine checks it ([updating packs](rule-packs.md#rerail-packs)). A pack npm cannot be asked about gets a `warning:` line. A pack that does not install or load, or whose npm install has not finished at 1 min 20 s, is put back alone, the others still move, and the update exits 1 with the new core active. If another Rerail process holds the rule packs past the 5 min Rerail waits for them, the packs after that one are not tried: each gets a line, and the packs already moved are still listed.

Steps 2 to 4 and 6 each print a line on stderr as they start. On a terminal the line counts the step's time up; elsewhere (a coding agent, CI) a step that runs past 30 s prints `… still running after 30 s`, then again every 30 s. An npm request warns that npm may be stuck after 30 s and is stopped at 3 min; the download warns at 3 min and is stopped at 20. Step 6 asks npm about each pack with requests stopped at 1 min each, then installs each pack as a step of its own. A stopped npm that has not exited 5 s later is killed. A stopped step fails the update, and the version that was active stays active. A version change prints `Updated Rerail <old> → <new> in <time>` on stdout.

An agent that can't be re-registered is named with the reason, the rest are refreshed, and the update exits 1 with the new version active. One whose configuration can't be read is named and skipped. Coming from a version without step 5, run `rerail install --refresh` once. Coming from a version without step 6 (0.1.5 and earlier), whose updater only lists the newer packs, run `rerail packs update` once.

</details>

## Run

`rerail daemon start` runs the rules kernel, transcript database and browser view as one background daemon.

```sh
rerail daemon start            # background daemon on the port it last ran on, else http://127.0.0.1:4737/ (a free port when those are held), opens nothing
rerail daemon start --open     # same, then opens the browser view, unless BROWSER=none
rerail daemon start --host 0.0.0.0 --allow-remote --public-host rerail.example --tls-cert cert.pem --tls-key key.pem   # bind off loopback over https (see below)
rerail daemon start --workspace-root <dir>   # serve, and look for Git, as if started in <dir> rather than the current folder; a coding agent's session that starts the daemon passes its own folder this way
rerail start                   # start Rerail in this checkout and the checkouts inside it (--repository: every checkout); in a repository that is not set up, first runs set-up's questions there
rerail stop [<host> [<session-id>]]   # stop Rerail in this checkout and the checkouts inside it (--repository: every checkout); the shared daemon keeps running for other checkouts and coding agents, and the reply names rerail daemon stop. A coding agent's host sets the reply's command sigil, and its session (rerail stop codex: CODEX_THREAD_ID) makes the reply name the rules that steered it. In a Git checkout Rerail was never started in, it records the checkout as stopped, so the session-start note saying Rerail is off there goes quiet, and says Rerail stays off and how to start it; outside Git and in your home folder there is nothing to stop and nothing is recorded
rerail state                   # prints started, stopped, or not-set-up for this checkout; --set-up prints set-up or not-set-up; --never-started prints never-started where nobody ever started, stopped or set up Rerail in this Git checkout (the session-start note's check), else not-never-started, also where Git or the database cannot be read; both flags at once is a usage error
rerail status                  # whether Rerail is on here (or that a coding agent's session recorded this checkout by its remote alone, so no rule runs until you run rerail start here in a terminal of your own), then the daemon, its engine and its model (Model: ok, or the problem and file, e.g. checksum mismatch (model.safetensors)), and the port it tried first when another process held it; while Rerail is on in a repo, the connected coding agents Rerail has recorded no session of yet, each with the step that makes it run Rerail (it reads Rerail's own records, not the agents' settings); exit 3 when the daemon is not running, 4 when it does not answer, 5 when its engine or model is not ok or SQLite reported damage in its database
rerail manage [--print]        # prints the dashboard's Overview URL and opens it; --print only prints, and so does BROWSER=none; piped, it prints the plain URL and the daemon opens the page
rerail session [<host> <session-id>] [--open]   # this session's status line and page URL, or recovery steps when damage prevents the summary; --open opens the page, unless BROWSER=none
rerail daemon stop             # shut the daemon down for every checkout and coding agent; a graceful stop (SIGTERM, or on Windows a request over its API), which goes on running the events the daemon took in, answers each one that ends, and cuts off a coding agent's request that stops arriving partway once it has sent nothing for a second or two; forced termination after 10 s, and an error if the process outlives that by 5 s. Run in your own terminal, it records your PATH for the daemon a session starts next, as rerail daemon start does. The sessions the daemon held end their records; one still running in a checkout where Rerail is started opens again at its next hook, which leaves its event for the daemon it starts (that daemon checks it as it starts), unless RERAIL_AUTOSTART=0; the stop says so
```

<details>
<summary>Native binding check before launch</summary>

Before spawning, `rerail daemon start` probes the `better-sqlite3` binding under the daemon's Node. It rebuilds the binding in place if a Node upgrade changed the ABI. If it still fails, the launch stops with the reason rather than crashing into `~/.rerail/daemon.log`. Autostart runs the same check, and `rerail update` applies it to an installed version that fails validation.

</details>

### What the daemon serves

The daemon owns the resident kernel and exposes the database over HTTP, OpenAPI and MCP.

- **`GET /healthz`**: version, health, and engine and model status.
- **`GET /openapi.json`**: OpenAPI 3.1 for `/api`.
- **`POST /mcp`**: MCP Streamable HTTP, each `/api` operation a same-named tool.
- **`/api/*`**: the operations below.
- **`GET /api/changes`**: the server-sent event stream the dashboard follows instead of reading everything every few
  seconds. Not an operation, so neither MCP nor the OpenAPI document lists it.
- **Anything else**: the bundled UI.

<details>
<summary>Endpoint details and degraded modes</summary>

The daemon writes rules and work links; the shared runtime records harness events.

- `/healthz` reports version, pid, database path and presence, kernel status, `installedAt`, `update` (the daily
  update check's last answer, `{ latest, checkedAt }`, or null; [Update](#update)), `updateChannel` (the channel `update-state.json` records, the one Rerail and its rule packs update from, or null for a checkout's daemon and under a signed customer profile), and `model`: bundled model files checked once per process against `model/manifest.json`, `ok` or the problem and file. `healthy` means engine and model are ok; `status` only means the daemon answers.
- `/mcp` is stateless and JSON-response. Non-POST gets `405 Allow: POST`; there is no SSE listener or transport session.
- `/api/changes[?checkout=<path>]` stays open while the dashboard tab shows. Each message's data is a change token: it
  is sent at once, again when a commit to the database becomes readable or a pack is installed or removed, and
  every 5 s, so the page can tell a daemon that stopped answering from one with nothing to say; the
  checkout's own rules and branches, and while Merge Assist is on for its GitHub repository the daemon's gh hosts file,
  are read at that 5 s message, and a token that moved is sent once read, so a login, logout or switch made with gh
  shows on an open Merge Assist page within about 5 s. A message
  named `conflicts` comes at each Merge Assist conflict event. The page reads again when the token moves: a single
  commit at once, and while changes keep coming, each within 5 s of being written. It also reads at a 5 s message once its activity
  window has moved on, or while its Merge Assist page shows a scan running or gh signed out, missing or unavailable,
  and, while that page shows gh signed in, when the status says the daemon reads gh again (`readAgainInMs`): that
  status starts the read, and the page asks at most every 5 s until a status shows what gh said. A
  failed read is tried again after 10 s, doubling to 30 s, and the read that answers again opens a new stream. A stream
  that misses two 5 s messages before its first one, as behind a proxy or a scanner that holds streamed responses until
  they end, makes the page read every 5 s until a stream brings a message, whatever earlier streams did. Behind such a
  proxy the page shows Connecting… for those 12 s after it loads, and after a daemon restart reads nothing for the 12 s
  after the read that found the daemon back. A browser without Web Locks, or a page that is not a secure context, holds
  no stream and reads every 5 s. A daemon that stops closes the stream. The records the daemon writes for sessions and
  checks, and the dashboard's own writes, are sent at once, and so is another process's commit on Linux and macOS. On
  Windows a commit of the `rerail` command, which waits for the disk, is sent at once too; another process's other
  commits, which do not wait for it, are sent when that process closes the database, and otherwise at the next 5 s
  message: Windows reports no change to the database's files for such a commit until the file is flushed or closed.
- UI client-side routes fall back to `index.html`.

Without the native addon the daemon still runs: `status`, `/healthz` and the UI header report the kernel unavailable, and transcripts stay readable. Model files can fail `model/manifest.json`; a clone without Git LFS has a pointer for `model.safetensors`. Then `rerail status` prints `Model: checksum mismatch (model.safetensors)` and exits 5, and `/healthz` reports it. The dashboard header turns red naming the file, and session attaches fail until the files are fetched and the daemon restarted.

</details>

### API operations

Every operation is both an HTTP route under `/api` and an MCP tool of the same name, but for one of an [experimental feature](internal-testing.md) the daemon runs without (its `experiment`): that one answers `404 experimental-off` and is left out of the MCP tool list. Each is defined once (id, route, zod schemas, handler) in `src/api/operations.ts`, `src/api/repository-operations.ts` or `src/api/merge-assist-operations.ts`, so a new operation needs no other wiring.

<details>
<summary>All operations, wiring and error codes</summary>

| Operation (HTTP and MCP tool) | Route | Purpose |
| --- | --- | --- |
| `repositories_list` | `GET /api/repositories` | Known repositories: key, name, aliases, set up, started, checkout count. A repository whose stored aliases are not a JSON array (a damaged file or a hand edit) lists with none, and one whose array holds an item that is not a string lists without that item; `daemon.log` names it once. |
| `repository_context_get` | `GET /api/repository?repository=&checkout=` | A repository's clones and checkouts (own and effective state), and the caller's checkout and folder. |
| `repository_checkouts_list` | `GET /api/repository/checkouts?repository=` | The repository's accepted checkouts on disk, main checkouts first: `main` (a clone's own checkout; false for a linked worktree), `branch`, effective `state`, and `onlyHere`: the rules in its `.rerail/rules` no main checkout holds, which run in it alone. Reads each checkout's rules folder and branch, so the dashboard asks it only when a person opens a repository's checkouts. |
| `repository_rules_get` | `GET /api/repository/rules?repository=&checkout=` | Rules per attachment folder with on, mode, suppressions, config, what decided each, `languages` (the registry ids of the languages whose files the rule reads, each id apart; empty for a rule that reads tool calls or no language's files in particular), `addedAt`, and `updatedAt` and `copiedFromRuleId` for your rules; unresolvable ones marked unavailable (`missing`, `conflicts-with-library`, or `being-read`: your `.rerail` rule while Rerail reads its file, which runs once read). |
| `repository_settings_set` | `PUT /api/repository/settings` | On/off, mode, `suppressions` per repository or checkout (`owner`) and folder; By Rerail code rule `config` (whole repository). Null clears; an omitted value is kept. Stored options that are no JSON object (a damaged file or a hand edit) stay as stored until a change names `config`, and the answer gives them as `config: null`; the rule's `configError` in `repository_rules_get` says why. |
| `repository_follow_gitignore_set` | `PUT /api/repository/follow-gitignore` | Follow `.gitignore` (default on): ignored files aren't audited (shell writes, direct edits, repository audits); tracked files are. A tool edit it leaves unchecked, and a change that makes Git's ignore rules ignore more, are recorded on the session (`sessions_get` `gaps`; [what is and isn't](in-session-surfaces.md#files-git-ignores)). New sessions only; summary field `followGitignore`. Agents may only turn it on, before set-up. |
| `repository_attachments_set` | `PUT /api/repository/attachments` | Add or remove packs, By Rerail rules and library rules per folder, with optional settings. The first addition (or `configure: true`) sets the repository up. |
| `repository_start` | `POST /api/repository/start` | Start; `scope` is `checkout` (and checkouts inside) or `repository`. |
| `repository_stop` | `POST /api/repository/stop` | Stop, same scopes; rules and history kept. |
| `repository_link` | `POST /api/repository/aliases` | Resolve another remote address here. People only. Refused, naming the repository, while its stored aliases, or those of the repository the address names, are not a JSON array. |
| `repository_rules_try_again` | `POST /api/repository/rules/try-again` | `{ repository \| checkout, ruleId? }`: run again the `.rerail` rule set Rerail turned off holding that rule, all its rules, because a run of it passed its deadline or memory (`inactive.code` `budget-stop` in `repository_rules_get`), or every such set of the repository where `ruleId` is omitted; each runs at its next check. Answers how many stops ended. People only. |
| `repository_reset` | `POST /api/repository/reset` | Clear history like `rerail reset`. Ended sessions go; running ones keep recording; rules and settings stay. People only. |
| `checkouts_accept` | `POST /api/checkouts/accept` | `{ checkout }`: accept a recorded checkout into the repository it is recorded under, as `rerail start` there in a terminal outside a coding agent's session does. A checkout a coding agent's session recorded into a repository Rerail already knew, by its remote alone or by a clone id no accepted checkout's Git lists it under, runs none of that repository's rules and places no coding agent there until it is accepted ([what a coding agent may change](#targets-and-what-a-coding-agent-may-change)). People only; `409 checkout-not-accepted` when the folder now holds another clone than the one recorded there. |
| `rules_activity` | `GET /api/rules/activity?since=&repository=` | Per rule since a time: `violations`, the rule broken at one place in one checkout, once however many audits or sessions found it ([decision 0793](final-shape/decisions/0793-what-one-violation-is.md)), so the length of the rule's `violations_list` less its unattributed rows (`loggedViolations`, those every audit recorded on Log; `deliveredViolations`, those a steer reached the agent for, and `declinedDeliveredViolations`, the declined ones among them), sessions, last sighting, `audits`, `rerails` (steers delivered); `unattributedViolations`, the violations of changes no agent claimed that no agent's audit in range found too, counted apart from every other figure, each once as `violations` counts them; removed rules with violations as `removed: true`. `sessions: { started, active, withViolations, steers }`: `active` counts the sessions with an event (else their end, else their start) in range, so a session started earlier and still running counts; `steers` the steers that reached a coding agent, as the sessions' status lines count them. A steer whose stored record is no JSON (a damaged file or a hand edit) is not counted, and `daemon.log` names its session and event once; one whose `ruleIds` is no list counts for no rule. |
| `rule_packs_list` | `GET /api/rule-packs?repository=&checkout=` | Packs with npm package, publisher (`rerail`, or a third party's scope or package name), `languages` (those it is for, the one it is filed under first; where its `pack.json` does not say, the languages its rules read) and rules (kind, title, group, mode, on/off, examples, and `dimensions` and `tags` where the pack or the rule's document gives them: [rule dimensions](rule-dimensions.md)). With a checkout (MCP: the caller's), also its `.rerail/rules` and its repository's main checkouts' as pack and publisher `worktree`, skipped files in `skipped`; with a repository alone, its main checkouts' `.rerail/rules` as that pack, as `repository_rules_get` lists them for it. Each pack its `.rerail` configuration (`.rerail/rerail.json` or `.rerail/packs.json`) keeps in the repository has `repositoryPath`: the `path` of its entry ([repository packs](repository-packs.md)). A pack or file skipped only while the daemon reads a `.rerail` rule file of it has `beingRead: true`: nothing is wrong with it, and it loads once read. Read-only. |
| `migrations_pending` | `GET /api/migrations?repository=&checkout=` | What `rerail migrate` has pending after an update ([upgrading](upgrading.md)): each step with its `scope` (`machine`: this computer's Rerail, applied by `rerail migrate --apply`; `repository`: the checkout's files, applied with `--repository-files`) and a one-line `summary`; Overview shows it. Compiles no rule, uses no network; changes nothing. |
| `rule_packs_recommend` | `GET /api/rule-packs/recommendations?repository=&checkout=` | Packs fitting a checkout: rule count, reason, folder. Local; changes nothing. |
| `rule_packs_published` | `GET /api/rule-packs/published?repository=&checkout=` | The packs `rerail packs recommend` offers, installed or not: version, languages, rule count, `risks` (of the rules it turns on, how many guard against each risk), installed version, and reason and folder where it fits the checkout. A person's read asks npm when no list is held or it is a day old; an agent's gets what is held. Installs nothing. |
| `coding_agents_list` | `GET /api/coding-agents` | Per coding agent: `found`, `connected`, `problem`, and whether its tools can read Rerail's data (`rerailData`: `access` is `kept-out`, `file-tools` or `open`, with `why`, and `fix`: what a person can do to keep the rest of its tools out, or null). Dry run; shown in Settings and `rerail status`. |
| `rerail_rules_list` | `GET /api/rerail-rules?kind=` | By Rerail rules with their pack. |
| `library_rules_list` | `GET /api/library-rules?kind=` | The custom rules kept on this computer (the library), and `quarantined`: those stored that fail validation, or whose stored document is no JSON (a damaged file or a hand edit), which run nowhere; `daemon.log` names such a document once. One with `code: being-read` is a `.rerail` rule Rerail is still reading, not a broken one: it runs once that read is done, and no check fails for it. A coding agent sees only those its own repository adds and those no repository adds. |
| `library_rules_get` | `GET /api/library-rules/{id}` | One custom rule kept on this computer. Another repository's rule is `404 rule-not-found` for a coding agent. |
| `library_rules_upsert` | `PUT /api/library-rules/{id}` | Update an existing rule kept on this computer (`attach: true` adds it to the target), or store an edited copy of a By Rerail rule; brand-new custom rules are refused (`409 new-rules-in-repo`) and belong in `.rerail/rules/`. |
| `library_rules_remove` | `DELETE /api/library-rules/{id}` | Delete your rule, its attachments and settings. |
| `library_rule_move` | `POST /api/library-rules/{id}/move` | Write a movable rule kept on this computer into the target checkout's `.rerail/rules/` folder, keeping the local copy as a fallback for other branches until it auto-retires on the default branch; refused (`403`) for coding agents and (`409`) for edited copies of By Rerail rules or gitignored paths. |
| `library_rule_remove_local` | `POST /api/library-rules/{id}/remove-local` | Remove the repository's local copy attachment (and the library row when no other repository attaches it) once the rule is on the default branch (or in the checkout with `force: true`), preserving `rule_settings`; refused (`403`) for coding agents. |
| `sessions_list` | `GET /api/sessions?since=&limit=&cursor=&repository=` | Sessions most recently active first (newest event, else end, else start; `since` filters on the same), with counts: `violationCount` (the violations its audits, and the ties it is a claimant of, found, each once, as `rules_activity` counts a rule's and `violations_list` with its `sessionId` lists them), `steers` (the steers that reached its agent, as its status line counts them: events, so they can outnumber its violations), `steeredViolations` (some audit recorded them in Steer mode), `deliveredViolations` (of those, the ones a steer reached the session's agent for), `declinedViolations`, `declinedDeliveredViolations` (the declined ones among the delivered), `sharedViolations` (the shared violations, those of a tie another session claimed too: they count in each such session's row, so the rows can add up to more than the repository's figures, which count them once), `lastEventAt`; `total`, `nextCursor`. With `repository`, a shared violation counts only when that repository recorded it: a session of another repository can claim one here, and its agent's edits there are that repository's to count. |
| `sessions_get` | `GET /api/sessions/{sessionId}?repository=` | Summary with `gaps` over the whole transcript: undelivered events, events whose records a power cut or an operating system crash took (`lostEvents`; [Rerail database](#rerail-database)), boundaries answered before checks ran, tool edits left unchecked because Git ignores the file (`ignoredEdits`), changes seen that make Git's ignore rules ignore more (`ignoreRuleChanges`), the places the shell-write check could not fully check, each once in the session (`discoveryGaps`, the places recorded, at most 1,000; `discoveryGapsMore` when it met more), and for a person the first 20 with path and reason (`discoveryGapPlaces`); and `declined`, the steers the coding agent declined with `rerail feedback`: each note's reason and the audit it answers, and how many steered violations that covers, with `repository` counted as `sessions_list` counts them. A stored event that does not read (a damaged file or a hand edit) counts as none, and `daemon.log` names its session and event once: a steer record that is no JSON is not in `hud.steeringCount`, a rule coverage or HUD tracking record that is no JSON object of the fields Rerail writes reads as none, and a dropped or lost events record that is no JSON adds nothing to `gaps`. |
| `session_events` | `GET /api/sessions/{sessionId}/events?after=&before=&limit=` | Ordered events, at most 500 per page, forward from `after` or the page before `before`; `nextAfter` continues. Agents get some payloads withheld ([details](#what-a-coding-agent-may-read)). |
| `work_links_list` | `GET /api/sessions/{sessionId}/work-links` | A session's external references. |
| `work_links_add` | `PUT /api/sessions/{sessionId}/work-links` | `{ kind, reference, url? }`; re-linking updates the url. |
| `provenance_claims_add` | `PUT /api/provenance/claims` | `{ sessionId, agentId?, paths, until? }`: an agent wrote these absolute paths (a code generator, a formatter daemon); a change to one from a minute before the claim on, until `until` when given, counts that agent as a claimant. Adds a claimant, never removes one, and only for a change in the repository of the claimed session. A coding agent claims only files of its own repository, each path taken through its links: another is `403 agent-not-permitted`. `{ claims }`. `rerail provenance claim` calls it. |
| `provenance_dispatch` | `PUT /api/provenance/dispatch` | `{ sessionId, by: { sessionId, agentId? } }`: records the agent that started the session (its lineage), for a launcher that does not pass `RERAIL_SESSION_ID` on. History shows it; attribution uses it from the session's next open (a start, or a reopen after idle suspension or a daemon restart), not while the session is open. |
| `audit_settings_get` | `GET /api/sessions/{sessionId}/audit-settings` | Defaults (`scope`, `mode`, experimental `steerStrategy`) and the first `repositoryAudit` for the session's canonical workspace, with its `repositoryAuditRecord`. Settings whose stored text is no JSON object (a damaged file or a hand edit) read as the defaults, which the checkout's sessions then run with, and `daemon.log` names the checkout once; `audit_settings_update` saves over them. Settings that hold a key or a value this version does not know (as a newer Rerail can write), or leave a setting out, read in part: each setting it takes as stored, any other, or one left out, as its default; `daemon.log` names the checkout once, and `audit_settings_update` keeps each such key or value it does not set. |
| `audit_settings_update` | `PATCH /api/sessions/{sessionId}/audit-settings` | People only (`rerail settings`). Set defaults, which outlast the session: `mode` `steer`/`log`; `steerStrategy` `message`/`rewind`/`subagent`. |
| `audit_requests_create` | `POST /api/sessions/{sessionId}/audit-requests` | Internal testing; experimental: the four audit-request and repository-audit operations answer `404 experimental-off`, and are no MCP tools, unless the daemon runs with `RERAIL_EXPERIMENTAL_REPOSITORY_SCAN=1`. Queue an audit for a session. |
| `audit_requests_list` | `GET /api/sessions/{sessionId}/audit-requests` | Internal testing; experimental. `{ auditRequests }` with their `auditIds`. A request whose stored paths or audit ids are not a JSON array of strings (a damaged file or a hand edit) is left out, and `daemon.log` names it once; queued, it fails rather than run. |
| `audits_list` | `GET /api/audits?auditId=&sessionId=&status=&scope=&mode=&origin=` | `{ audits, total }` with `violations` and failures; `mode` is run mode, `origin` is `ongoing` or `scan`. An audit whose stored rule provenance, rule revisions, paths, violations or failures are not a JSON array of their items (a damaged file or a hand edit) lists with that list empty and one more failure for each that says so, and `daemon.log` names it. `attribution` is `writer`, `tie`, `unattributed`, or null for an audit from before; `claimants` the agents (`{ sessionId, agentId? }`) its change is attributed to; `logReason` why a Log audit told no one (`rule`, `approval`, `unattributed`, `rewind`). `sessionId` is null for an audit no session owns (an unattributed change, a tie, or before attribution a change in another worktree), which names the repository in `repositoryId`. |
| `violations_list` | `GET /api/violations?since=&ruleId=&sessionId=&attribution=&limit=&cursor=&repository=` | Violations newest first, each once ([decision 0793](final-shape/decisions/0793-what-one-violation-is.md)), shown by its newest finding (an agent's audit's before an unattributed one's), with `ruleId`, `clauseId`, session (null for one of an audit no session owns), `host`, `auditId`, `checkout` (the checkout or worktree its audit checked, which `path` is relative to), `findings` (how many audits found it) and `firstAt`, `steers` (each audit that steered it: when, whether a steer reached an agent, and the reasons of notes that declined it), `logged` (the agent was never told: every audit or rule was in Log mode), `delivered` (a steer of its rule reached an agent after one of its audits finished: a receipt naming the rule in the ledger of its session, or of a session that claimed its tie; with `sessionId`, of that session alone, as its row counts them), and the audit's `attribution`, `logReason` and `claimants` (each with its session's `host`, null when the session is not recorded; with `repository`, that repository's sessions alone, whose receipts and notes alone mark it, and `claimantsElsewhere` how many sessions of other repositories it leaves out); `total`, `nextCursor`. `sessionId` lists the session's own audits and the ties it is a claimant of. A violation whose audit's stored `violations_json` holds no JSON object for it (a damaged file or a hand edit) is left out of its page, which then holds fewer than `limit`; `total` still counts it, and `daemon.log` names the audit once. |
| `presentation_get` | `GET /api/presentation?repository=&host=&sessionId=&onDemand=&spelling=` | The presentation preference that applies, optionally with that session's status ([Hiding the footer](in-session-surfaces.md#hiding-the-footer)) and `hookFailures`: how many of the session's events its hooks could not hand to Rerail (the hook failure log) since its newest recorded event, absent when none. On Windows, `spelling` is the folder as its host spelt it, read only for a start or stop Rerail 0.1.4 saved under it. |
| `presentation_preferences_list` | `GET /api/presentation-preferences` | The stored presentation preferences. A coding agent sees the database's defaults and those of folders in its own repository. |
| `presentation_preferences_upsert` | `PUT /api/presentation-preferences` | Set `compact` or `silent` for a repository and coding agent; people only. |
| `presentation_preferences_remove` | `DELETE /api/presentation-preferences?repository=&host=` | Remove an override, so the next default applies; people only. |
| `repository_audits_list` | `GET /api/repository-audits` | Internal testing; experimental. Each repository's `repositoryAudit` and latest `audit` summary with `violationCount`. |
| `repository_audit_entries_list` | `GET /api/repository-audits/{auditId}/entries?kind=&mode=&code=&path=&q=` | Internal testing; experimental. Paged entries; `kind` `violation`/`failure`, `mode` the rule's mode. A stored list that does not read lists as `audits_list` lists it: no entries, and its failure instead. |
| `merge_assist_get` | `GET /api/merge-assist?repository=&checkout=` | Internal testing; experimental: every `merge_assist_*` operation answers `404 experimental-off` unless the daemon runs with `RERAIL_EXPERIMENTAL_MERGE_ASSIST=1`. [Merge Assist](#merge-assist) for one checkout: on or off, the branch and base branch, `gh`'s readiness (`missing`, `signed-out`, `signed-in`, `not-github`, `unavailable` when its sign-in could not be read, `unchecked` while Merge Assist is off, when no `gh` runs) as `gh` last said it, with when (`readAt`; a status runs `gh` for it in its answer when none was read for the daemon's `gh` configuration folder and whether `GH_TOKEN` or `GITHUB_TOKEN` is set, or `gh`'s sign-in file changed since, and in the background, for the next read, once the reading is five minutes old, one minute while `gh` could not tell) and `readAgainInMs`, how long until a status reads `gh` again, counted on the daemon's clock (0 once due, while that read runs), whether a scan is running, the last scan (`lastScan`: when, how many branches and pull requests it compared, and what it could not read), the person's `settings`, and the in-flight `conflicts`, open ones not quiet first and then newest first, then the latest 20 dismissed (each with `quiet`, `summary`, the hook command's last answer, `hook`, and, once dismissed, `dismissal: { name, at }`; a dismissed one keeps no hunks). Reads only. |
| `merge_assist_settings_get` | `GET /api/merge-assist/settings?repository=&checkout=` | Internal testing; experimental. The person's Merge Assist settings for the checkout's repository: `{ hook }`, the conflict hook command `{ command, timeoutSeconds }` or null. Reads only; a coding agent may read them. |
| `merge_assist_scan` | `POST /api/merge-assist/scan` | Internal testing; experimental. Find the checkout's in-flight conflicts now: overlapping changes with open pull requests, listed afresh through `gh`, and with branches checked out in other worktrees of the repository (recent remote-tracking branches when pull requests cannot be read). A coding agent may scan only its own checkout and the checkouts inside it. |
| `merge_assist_settings_set` | `PUT /api/merge-assist/settings` | Internal testing; experimental. `{ enabled?, hook? }`, at least one: `enabled` turns Merge Assist on or off for the checkout's repository (off fires `closed` for every open conflict, then clears every checkout's conflicts, last scan and `gh` readiness; the settings stay); `hook` sets the conflict hook command, `{ command: string[], timeoutSeconds? }` (an argv array of 1–64 non-empty strings, run without a shell; 1–60 seconds, 10 by default), or `null` removes it. Answers the status. People only. |
| `merge_assist_conflict_dismiss` | `POST /api/merge-assist/conflicts/dismiss` | Internal testing; experimental. `{ repository?, checkout?, conflictId }`: dismiss an open in-flight conflict as not a conflict. It stays dismissed for its question and that branch, and the conflict hook hears `closed` once. Answers the status. People only: a coding agent reads conflicts through `merge_assist_get` and gets `403 agent-not-permitted` here; a conflict already dismissed is `409 invalid-state`, an unknown one `404 not-found`, and with Merge Assist off `409 disabled`. |

`violations_list` also accepts `outcome=logged` (Log only), `outcome=steered` (sent and not declined), or `outcome=declined`. Omit `outcome` for all rows. Unattributed rows do not match an outcome. Use the same filters on each page.

`src/api/http.ts` mounts the operations with Hono and emits OpenAPI; `src/api/mcp.ts` registers them as MCP tools.

Validation failures return `400 { error: "invalid-request", issues }`. Handler errors carry a status and a code: `rule-not-found`, `rule-id-mismatch`, `rule-conflict`, `repository-audit-not-found`, `target-required`, `target-mismatch`, `agent-not-permitted`, `invalid-cursor`. A write whose change was made but could not be confirmed on the disk (its log's sync failed) answers `503 not-on-disk`, whose message says so and that trying it again may make the change twice; the dashboard shows that message, and MCP, `rerail scan` and `rerail settings` show `not-on-disk: <message>`. A change of rule settings (`repository_settings_set`, the dashboard's save) or of a checkout's scan settings (`audit_settings_update`, `rerail settings`) waits for another process's write lock, as `rerail scrub` holds it, without holding the daemon's other answers; once that process has held it for 5 s, the change is not made and answers `503 database-busy`, whose message the dashboard shows and `rerail settings` prints as `database-busy: <message>`.

</details>

### MCP bridge

`rerail install` registers a `rerail` MCP server with OMP that relays requests to the running daemon. OMP lists it under `/mcp`; run `/mcp reload` if the daemon started after the session. Other harnesses can run the same command or read the URL from `daemon.json`.

<details>
<summary>How the bridge finds the daemon</summary>

`rerail install` (and `rerail setup`) adds a `rerail` entry to `~/.omp/agent/mcp.json`, beside the extension symlink. It is a stdio server running the installed `rerail mcp-bridge` (`{ "command": "<node>", "args": ["<install>/dist/cli/cli.js", "mcp-bridge"] }`). `--remove` deletes only that entry.

The bridge relays to the daemon recorded in `daemon.json`, following port changes and restarts, so the entry never needs editing. It first waits for that daemon's `/healthz` to answer with the recorded pid. A stale file therefore yields "Rerail daemon is not running" rather than reaching whatever holds the port.

The bridge relays one request at a time, in the order they come. Before it sends one, it gives the daemon 30 s from the moment it takes the request to pass its checks: on Windows the daemon's engine proving it holds the access capability, then the `/healthz` check of a newly recorded daemon. A check that starts with less than 2 s of that left still gets 2 s. The daemon then has 30 s from the send to answer. A daemon busy in an audit is waited for and answers; one still silent at either bound gives "Rerail daemon is running but did not answer within 30 s".

On Windows, while other clients hold every instance of the engine's pipe, as hooks waiting on a busy daemon do, the proof keeps trying for a free instance within the checks' 30 s; a daemon that frees none in that time is reported as running but not answering.

After that check a request costs one file read, and the bridge re-checks only on connection failure. Suppose a checked daemon is killed with SIGKILL, its pid is reused, and another daemon takes its port before the next request: that request reaches the other daemon.

</details>

### Targets and what a coding agent may change

`/api` callers are people; `/mcp` callers are coding agents. This scopes agent tools; it is not authentication, since any local process can call `/api`. The CLI runs as the person too: a coding agent with shell access can run any `rerail` command, the people-only ones included, so the people-only rules here cover the `/mcp` surface.

An agent reaches only its checkout's repository and checkouts nested in its own, and may change little there. Its checkout counts only as Rerail recorded it, never by its Git remote or clone id file alone. Anything else is `403 agent-not-permitted` with the dashboard URL to do it there: `<origin>/?repository=<key>&checkout=<path>#rules`. See [Rule scoping](rule-scoping.md).

<details>
<summary>Targets and exactly what an agent may change</summary>

Repository and rule operations take a target in the query or body: `repository` (a key such as `remote:github.com/acme/app` or `clone:<id>`, or an alias), `checkout` (an absolute path; wins over `repository`) and `folder`. An MCP call with neither uses the caller's checkout, from the `x-rerail-caller-cwd` header the bridge sends: the URI-encoded real path of the session's starting folder.

The caller's checkout places it in a repository only when Rerail recorded that checkout, its clone id file still names the clone it was recorded with, and the record is accepted; or when it is a linked worktree an accepted checkout of the clone lists in its Git registry. A person's recording is accepted (`rerail start`, set-up, run outside a coding agent's session), and so is a session start's recording of a new repository, which it keys by the clone id (`clone:<id>`), never by the remote: only a person's recording makes a remote-keyed repository or joins one by its remote, and when it joins one, the checkouts of other clones there that no person recorded or accepted lose their acceptance. A session start, or a Rerail command run inside a coding agent's session (`/rerail-start` included, except in OMP and Pi, where it is a slash command the person types and runs without the agent's session variables), that files a checkout under a repository Rerail already knew, by its remote alone or by a clone id no accepted checkout's Git lists it under, leaves it not accepted, as does a Rerail older than this one sharing the database for every checkout it records. Such a checkout counts as unrecorded: none of that repository's rules run there (a checkout around it judges its files), its sessions are filed under no repository, an agent there gets `403 agent-not-permitted` for repository reads and writes and no history, and a Rerail command from a coding agent's session that would start, stop, set up or add rules there is refused; the session-start note and `rerail status` say a person must accept it, naming no repository. A person accepts it by running `rerail start` there in a terminal of their own, or with `checkouts_accept`. A session start never records a recorded path again for another clone (a re-clone, or a clone id file removed or replaced): it fails, naming `rerail start`, and the session runs as in an unrecorded folder until a person runs it there. A nested checkout counts as inside the agent's own only when it is placed the same way.

`repositories_list` shows an agent only its own repository. Naming another, or calling without a caller folder, is `403 agent-not-permitted`. Within its reach, an agent may:

- start, stop and change settings in its checkout and those inside it;
- add rule packs to its repository, set up or not, with no settings or removals in the same call;
- change attachments and settings otherwise only before set-up, or to add a rule it creates in the same call, or its copy of a By Rerail rule;
- edit or delete your rule only where no other repository runs it;
- turn Follow `.gitignore` on, never off, set up or not: reading ignored files is the person's choice.

Status line preferences and ongoing audit settings belong to the person.

</details>

### What a coding agent may read

An agent reads only its own repository's history, since transcripts hold prompts and tool output and violations hold source. `session_events` gives it prompts, assistant text, lifecycle, steers and Rerail's bookkeeping; payloads it may not see become `{ withheld, reason }`.

<details>
<summary>How other repositories are hidden, and what is withheld</summary>

- `sessions_list`, `violations_list`, `audits_list`, `repository_audits_list` and `rules_activity` cover its repository. Naming another `repository` is `403 agent-not-permitted`, as is an MCP call without `x-rerail-caller-cwd`.
- Another repository's session or audit looks missing. `sessions_get`, `session_events`, `work_links_list`, `work_links_add`, `provenance_claims_add`, `provenance_dispatch` and the audit settings and request operations return `404 session-not-found`. `repository_audit_entries_list` returns `404 repository-audit-not-found`. `presentation_get` returns no `session`.

`session_events` withholds:

- every `result`'s `output`, since it may be a file's contents;
- a `call`'s `input` naming a hidden or secret-like path (`cat .env`, `.ssh/id_rsa`, `cat {.env,.npmrc}`, a Kubernetes `..data/`; see `src/engine/path-boundary.ts`), or a session-folder path linking to one (`docs/a.md` linking to `.env`), though not one merely inside a hidden folder like `node_modules/.pnpm/`. A call's first 64 tokens are resolved, the rest judged by name;
- a `call`'s `input` too deep or large to read whole;
- an event kind not listed in `src/engine/transcript-boundary.ts`, whole, as `{ withheld: "event payload", reason }`.

The check reads names, not a shell, so paths built at run time are missed. `rerail rules evidence` names such calls by tool only, and lists no Git-ignored standards file.

Violations in secret-named files (`secrets.yaml`, `credentials.json`, `token.txt`, `gcp-key.json`, `kubeconfig`, `prod.sops.yaml`, anything under `.aws/`; `SENSITIVE_FILE_NAMES` and `SENSITIVE_FOLDER_NAMES`; hidden alone doesn't count) reach an agent by rule and file only. The steer, `violations_list`, `audits_list`, `repository_audit_entries_list` and `audit_settings_get` withhold the message (which metavariables may fill with file text), captures, `variables`, fix, line, clause and code, and give every finding of one rule in one file the same id. The steer, `audits_list`, `audit_settings_get` and `repository_audit_entries_list` list it once per rule and file, the last with its `code` and `q` filters, order, pages and `total` matching that view; `violations_list` pages and totals, and `repository_audits_list`'s `violationCount`, still count each finding. The steer says the finding is withheld. The steer also judges a file by where it links from the folder the session runs in, and those lists do the same from the folder each finding was recorded in, when that folder is in the agent's checkout. People see full findings via `/api` and the dashboard.

Rules themselves keep off such files where their author could be an agent or the file's text could leave in a message: a `.rerail` rule reads none of them, judged by the real path with every link followed, and no file whose real path lies outside the checkout (so it reports nothing in one); and a JSON code rule a coding agent last wrote (through MCP, or `rerail rules add` and `/rerail-create` in its session; `rerail rules export` and `import` keep the mark), or a checkout's own rules (`.rerail/rules/` and the packs `.rerail/rerail.json` or `.rerail/packs.json` lists), runs on none. Other rules still check them.

</details>

### Network binding and TLS

The daemon binds `127.0.0.1` by default (`--port`, `--host` override). Any `--host` other than `127.0.0.1`, `localhost` or `::1` needs `--allow-remote`, since the whole network could then reach it.

A daemon reachable from other machines (off loopback, or answering a `--public-host`) serves https with `--tls-cert <pem>` and `--tls-key <pem>`. A self-signed certificate works: `openssl req -x509 -newkey ec -pkeyopt ec_paramgen_curve:prime256v1 -nodes -days 365 -subj /CN=rerail -keyout key.pem -out cert.pem`.

<details>
<summary>Certificate rules and pinning</summary>

`--tls-cert` takes the certificate, or a chain with the server's first. The daemon reads both inputs once at startup, including on loopback. On macOS and Linux either path may name a FIFO whose writer is already running, and on Linux `rerail daemon start` also accepts Bash process substitution, `<(...)`.

On macOS and Linux, one 10-second timer covers opening, checking the open descriptors, and reading the inputs. The key-permission check runs before that timer starts. A filesystem that stalls on that check can still delay startup. The daemon names and refuses a pipe with no writer or one whose writer has not finished by the deadline. It also refuses a path that opens as neither a regular file nor a pipe. The same rules apply when the daemon restarts itself. An empty or invalid PEM certificate stops startup with a line that names the file.

The key must be readable by its owner only: a key file with any group or other permission bit (such as `0644`), or on Windows one whose ACL lets another account read it (as a key under `C:\certs` inherits), is never served with; `chmod 600` it, or run the `icacls` command Rerail prints. With such a key, when you can read it, it parses as a private key and `--tls-cert` names its certificate, the daemon still starts, for this computer alone: it serves `127.0.0.1` over http and leaves out `--host`, `--public-host` and the TLS files, so hooks keep recording and steering, and `rerail daemon start`, `rerail status`, `daemon.log` and `daemon.json` (`remoteRefused`) say why. A key file that is empty, or cannot be read as a PEM private key (as a key that needs a passphrase cannot: Rerail takes none), is served on in the same way, whoever can read it, beside a certificate Rerail would take: the line names the file, and says too when others can read it. A start that asked for other machines (`--allow-remote`, `--public-host`) still exits 1, with the refusal on stderr, as does a later one that finds this daemon running; the loopback daemon keeps running, and comes back from a restart at its heap ceiling on loopback, still saying why, even once the key is fixed. Fix the key, then run `rerail daemon stop` and start it again.

Without TLS such a daemon won't start, since the access capability would cross the network in clear. `--insecure-http` overrides this for a trusted network: a container port published only on host loopback, or a local TLS-terminating proxy.

The daemon records an `https://` URL and its SHA-256 fingerprint (`tlsFingerprint256`) in `daemon.json` and prints the fingerprint. Rerail's clients (CLI, hooks, MCP bridge, OMP, Pi) accept only that exact certificate, whatever its issuer or names. Browsers warn; compare fingerprints.

</details>

### Access capability

Every request needs the daemon's access capability in the `x-rerail-access` header, or gets `401 { "error": "access-required" }`. The dashboard link carries a one-time code the page exchanges for it; `rerail manage` prints and opens that link.

<details>
<summary>Scope, storage and lifetime</summary>

The header covers routes, `/mcp`, `/native/*`, `/healthz` and `/openapi.json`. Only the page's static files (`/`, `/index.html`, its `.js`, `.css` and other files outside `/api/`) load without it, since npm ships them to anyone, the exchange of a link's one-time code, and a remembered browser's challenge and resume (below). The page then sends the capability on every request. `Host`, `Origin` and loopback are no boundary: another local user, or a sandboxed process allowed localhost, reaches `127.0.0.1:4737` as you do.

- **Value**: 256 random bits, stored as `accessToken` in `daemon.json` (mode `0600`) for Rerail's processes (CLI, hooks, MCP bridge, OMP, Pi).
- **Lifetime**: a new one every start, so a capability anything kept stops working once its daemon stops. A loopback daemon also writes it to `access-token` in the Rerail home (mode `0600`); a daemon started with `--allow-remote` or `--public-host` does not.
- **Browser**: the dashboard link is `<url>?rerail-access=<code>`, with a one-time code, never the capability. A Rerail process asks the daemon for the code with the capability (`POST /access/code`). The page strips the code from its address, then exchanges it once (`POST /access/token`, the code in `x-rerail-access-code`) for the capability, which it stores per origin (scheme, host and port); only the daemon's answer is stored, so a code the daemon refuses leaves what the browser holds as it was. A code works once, within 5 minutes: a link used already, expired, or kept in the browser's history grants nothing, and a browser that holds no capability for the running daemon, and is not one it remembers, is asked to run `rerail manage`. The page is served with `Referrer-Policy: no-referrer`. A header, not a cookie: cookies reach every port of a host, while a custom header can't cross origins without a CORS preflight, which the daemon never answers.
- **Remembered browsers**: only a link the daemon hands its own opener (`POST /access/open`, which every Rerail command that opens the dashboard uses, and the tray) remembers the browser that opens it; a link a command prints, whose code its caller saw, connects a browser until the daemon stops. With a remembering code, the page gives the public half of an ECDSA P-256 key WebCrypto keeps from its scripts, and a loopback daemon keeps it in `browser-keys.json` in the Rerail home (mode `0600`) with the origin it was given on. After a restart, the page's first `401` has it ask for a challenge (`POST /access/challenge`) and send it back signed (`POST /access/resume`, `{ key, challenge, signature }`); the daemon answers the new capability for a key the file lists, on that same origin alone. Both need the dashboard's own `Origin`. A key unused for 30 days is forgotten, at most 16 are kept, and a browser connected again replaces its own. Delete `browser-keys.json` to forget every browser; the daemon reads it at each use. The browser keeps the private key in its profile on disk, where a program that can read the profile can take it.

</details>

<details>
<summary>Where the link is printed</summary>

`rerail daemon start` prints a link at a terminal, but not when piped, as for a coding agent. For a daemon on every interface it says `127.0.0.1`; adjust the host. Piped, `rerail manage` prints the plain URL; at a terminal it prints a link with a code of its own before it has the daemon open the page. Every command that opens the dashboard (`rerail manage`, `rerail daemon start --open`, `rerail session --open`, set-up, `/rerail-manage` in every coding agent) has the daemon open the page (`POST /access/open` with the capability): the daemon mints the code and opens the link with its own opener and environment, in the command's Orca tab when it runs under Orca, so the code never reaches the command or its output, and the browser is remembered. At a terminal, where no browser opened, the command also prints a link with a code of its own, which connects a browser until the daemon stops. Set-up is the exception: it prints the plain URL, which connects only a browser the daemon remembers, and where no browser opened it says to run `rerail manage` in a terminal, which opens the page or prints a link with a code. Each printed or opened link has its own code. Links for coding agents (session-start note, a steer's `why?`) never carry one; a browser without the capability is told to run `rerail manage`. On macOS the browser opener runs as `/usr/bin/open`. On Linux `xdg-open` is used only from a `PATH` entry outside the repository, `node_modules` and relative folders, as Git is found, and runs with only those entries on `PATH`, and without `BROWSER`, the variables that load code into it or the browser (`LD_PRELOAD`, `LD_LIBRARY_PATH`, `LD_AUDIT`, `GIO_MODULE_DIR`, `GIO_EXTRA_MODULES`, `GTK_PATH`, `GTK_MODULES`, `GTK3_MODULES`, `QT_PLUGIN_PATH`) and an `XDG_CONFIG_*` or `XDG_DATA_*` variable that names a relative folder, one under `node_modules` or one inside the repository. It keeps the rest of the caller's environment, so the browser it starts keeps the session's display and settings.

</details>

An agent with a shell runs as you and can read `daemon.json`: the capability separates you from other users and sandboxes, not from that agent; only the operating system can. If the daemon rejects the recorded capability (edited, or another daemon's), `rerail status`, `rerail daemon start` and the MCP bridge say so; run `rerail daemon stop`, then `rerail daemon start`.

### Host and origin checks

Every request's `Host` header must name loopback, the `--host` address or a `--public-host` name, which blocks DNS rebinding.

<details>
<summary>Accepted hosts and response headers</summary>

Loopback alone doesn't authorize writes, because DNS rebinding lets a page on another site resolve its name to `127.0.0.1`. `Host` must name:

- `127.0.0.1`, `localhost` or `[::1]` on any port (port mappings and reverse proxies present ports the daemon never bound);
- the literal `--host` address (IP literals can't arrive by rebinding, and the daemon's state URL dials it);
- a hostname from `--public-host <name,...>`.

Anything else, including `/native/*`, `/mcp`, `/healthz` and the page, gets `421 { "error": "host-not-allowed" }` before routing. An `/api` write with an `Origin` must come from one of those hostnames on the addressed port, or gets `403 api-origin-forbidden`; Rerail's processes send no `Origin`. The page is served with `X-Content-Type-Options: nosniff`, its HTML with `Content-Security-Policy: frame-ancestors 'none'` and `X-Frame-Options: DENY`, so no site can frame it.

</details>

### Daemon state

`~/.rerail/daemon.json` (or `$RERAIL_HOME/daemon.json`) holds pid, port and database path; output goes to `daemon.log` beside it. Each line the daemon writes there starts with the UTC time it was written (`2026-11-11T15:33:02.123Z `); what Node or the engine write to the file directly, such as the report of a fatal error, has no time, nor do the lines of the `rerail daemon start` that a hook or session runs to start the daemon. `RERAIL_AUTOSTART=0` or `RERAIL_AUTOSTART=false` stops automatic daemon creation (any other value leaves it on): no hook, OMP or Pi session or set-up starts the daemon, so command hooks need an existing daemon or explicit endpoint, and OMP and Pi sessions an existing daemon. A hook or session that finds none records nothing and logs no failure; the session's start says so (Claude Code, Codex, OMP and Pi show the line, and Cursor's agent is asked to relay it), and `rerail status` and `rerail start` say the same: the daemon is not running, and `RERAIL_AUTOSTART=0` keeps hooks from starting it, so nothing is recorded until it runs. An OMP or Pi session attaches once the daemon runs. A daemon that runs but that hooks and sessions may not use, one of another Rerail package or, on Windows, of Rerail 0.1.4 or earlier, is not replaced either: the session's start says that nothing is recorded until a daemon from the active package runs, and to run `rerail daemon stop`, then `rerail daemon start`.

**Tray icon**: while the daemon runs on a desktop, an icon with the Rerail mark shows in the macOS menu bar, the Windows notification area or the Linux system tray, and goes when the daemon stops. The icon carries a "!" badge in its corner only when something needs attention: the daemon is unhealthy or an update is offered (monochrome on macOS, amber on Windows and Linux). Its menu shows, in order: a status line, "Rerail is running" or "Rerail needs attention: <why>", with a green or red circle, then "Version <v>" and "Home path: <path>", the Rerail home this daemon keeps its files in (`~/.rerail` by default; on macOS and Linux a home inside your home folder starts with `~`); Go to the Dashboard, which opens the dashboard; Repositories, a line for each repository Rerail knows on this computer with what its rules do, in the words of the dashboard's repository list ("12 rules on", "Off · 12 rules", "No rules added" or "Not set up"), a green circle where its rules run and a grey one where they don't, which opens the dashboard at that repository (the first eight are listed, and "<n> more…" opens Settings, which lists them all; a session's own count can differ, since it also counts its checkout's own settings and rules); Settings… (⌘, on macOS), which opens its Settings page; Documentation, which opens this documentation's site; "Update to <latest>", when a newer release is out, or "Update to the <v> release" on a computer that updates from `next` or `beta` once the version running is promoted to `latest` (as the dashboard offers it, [Update](#update)), which runs `rerail update`, after which the daemon restarts on the new version and its icon comes back with it (an update that fails reads "Update failed, see daemon.log", and a click tries it again); Restart, which closes the daemon and starts it again on the same version, with its icon; and Stop Rerail, which stops the daemon like `rerail daemon stop`, so a hook from a session that is still open starts it again. A daemon started with `RERAIL_TRAY=0` or `RERAIL_TRAY=false` puts up no icon. The daemon of a development checkout puts one up only with `RERAIL_TRAY=1`, so a developer's worktrees put up no icons of their own. There is no icon under CI, over SSH, for a daemon bound to a host other than loopback (`--host` with `--allow-remote`), or without a desktop session. On GNOME the Linux icon needs the AppIndicator extension; KDE, Xfce and Cinnamon show it without one.

<details>
<summary>Ports, reuse and the kernel socket</summary>

`daemon-port.json` remembers the last port (or `--port`), reused by a start without `--port` so the dashboard keeps its address across restarts (a new start still needs a new link, since its capability is new). When another process holds the port a start without `--port` tries first, the daemon listens on another and records the held one as `portTaken` in `daemon.json`; `daemon.log`, `rerail status` and `rerail daemon start` name it, since dashboard tabs open on that port now reach that process: close them, and find out what holds the port. `rerail daemon start` reuses a running daemon and says where; stale state from a crash or reboot is cleared. `stop`, `status` and `manage` run from the launcher you invoked, not the managed version, so they work mid-update.

A Rerail home has one daemon. The daemon holds `locks/daemon.lock` in the home for as long as it runs. Another daemon started there stops and names the first as soon as the first answers as the home's daemon. When the first does not answer, the new daemon waits up to a second for the lock and stops if the first still holds it. The daemon also checks every second that `daemon.json` still holds what it wrote and writes it again when it is gone or changed, so `rerail daemon start` and `rerail daemon stop` find a running daemon even after its `daemon.json` was removed. `rerail daemon stop` ends a daemon that does not answer only when the process `daemon.json` names holds that lock as the pid recorded beside it, or started no later than the `startedAt` time `daemon.json` records (the start is read on Linux and Windows), a time no more than 10 s past the reader's clock: a later one, as a daemon stamps before the clock is set back, would come after any process's start, so it proves nothing. It removes `daemon.json` and ends nothing of that process when the process started more than 10 s after that time, as one does after a daemon was killed and the system gave its pid to another program, or, when that process's start cannot be read or falls within those 10 s, when the lock is held by the process recorded beside it, which started no later than that record was written; when a daemon holds the home's lock, the stop then stops that daemon once it records itself again, or says which pid holds the lock, and when none does it says so. Otherwise it ends nothing, keeps `daemon.json` and says how to check the process: so for a busy daemon of Rerail 0.1.4 or earlier, which holds no lock, on macOS, where no start time is read (read from the code; no macOS run has shown it). The stop decides just before each signal it sends from those facts, never from what `daemon.json` says by then: a daemon still proven is ended whether its `daemon.json` is gone, unreadable or names another pid, as when its own shutdown removed it after another stop asked first, and one that outlives its `SIGTERM` is killed while one of those facts still proves it, its start included once it has let go of the lock. A daemon that held the lock when the stop began, whether it answered or was too busy to, and has let go of it since is ended while it runs, as when its exit runs on, unless its start reads more than 10 s later than that time or the lock belongs by then to another live process and `daemon.json` no longer names it. A daemon that did not hold the lock when the stop began, recorded beside the lock whose lock file is there and held by no one, and whose start does not prove it, is left to exit, and the stop says it stopped: a daemon lets go of the lock once it has closed. A missing lock file proves nothing. A process the stop no longer proves gets nothing: once it has exited the stop says it stopped; when the home's lock belongs to another live process by then and `daemon.json` no longer names the stopped one, as after a start replaced that daemon, the stop leaves the record as it is and says to run it again; while nothing proves it either way, the stop keeps every record and says how to check the process. Afterwards the stop removes `daemon.json` unless it cannot be read or names the live process that holds the home's lock as the pid recorded beside it, as a daemon a start launched meanwhile does. `rerail status` and hooks read the same facts within the lookup's own wait, and remove the record only when they prove another process; otherwise they say the daemon is alive but not answering. On Windows the start time is read through the engine (`GetProcessTimes`), a system call that needs none of that wait left; `rerail install --remove`, which deletes the folder the engine loads from next, reads it through the engine in a child process that has exited before that: the child is ended only when it has not answered within 30 s, and the stop then ends nothing and says that the read did not answer. Where that child gives no answer, as when the engine does not load, it reads through Windows PowerShell, which is ended at what is left of the stop's 10 s.

`daemon.json` also records `kernelSocketPath` (Unix socket or Windows named pipe), which hooks reuse; when another process already holds the default pipe name, the daemon listens on that name with a random suffix and records that one; `RERAIL_ENGINE_SOCKET` selects an explicitly managed endpoint. Events there need `x-rerail-access`. For a `RERAIL_ENGINE_SOCKET` socket, hooks send the capability from the Rerail home's `daemon.json` if it names the same socket.

On Windows, where any local user can create a pipe of any name, a hook sends its events to the pipe `RERAIL_ENGINE_SOCKET` names, with the capability, only when that pipe is the home's own daemon: Windows says the process serving the pipe is the daemon `daemon.json` records (its pid, started no later than it recorded itself), of any Rerail version, one before 0.1.1 getting the events with no capability; or else, only where Windows says no pipe of that name exists or cannot be asked, the engine on the pipe proves it holds the capability `daemon.json` records. The hook's lookup sends nothing, not even the proof's challenge, to a pipe Windows names as another process's, or to one that refuses to let Windows say which process serves it; its start check still asks the pipe `daemon.json` names for that proof, as every reader of `daemon.json` does, and a proof the start check got from that same pipe answers for both. Otherwise the hook sends nothing and says why, and `rerail status` lists it:

- nothing listens on the pipe: the Rerail daemon is not running; start it with `rerail daemon start`;
- other clients kept every instance of the pipe taken for 30 s, so Windows could not say who serves it;
- the pipe is not this Rerail home's daemon: Windows names another process as its holder;
- the pipe is there, but Windows refused to say which process holds it, and the hook gives the error Windows gave;
- the pipe could not be shown to be this Rerail home's daemon: Windows named no holder, or could not be asked because the native engine would not load in the hook's process, predates that question or failed while asking, and the engine on the pipe did not prove it holds the capability (within 30 s, or at all), or `daemon.json` records no capability for it to prove;
- no `daemon.json` says which engine the pipe must be.

The hook checks once and sends its events afterwards; [the threat model](threat-model.md#t14-smaller-local-exposures) states how long that can take and what it leaves open.

</details>

### Session storage

Each session keeps its ledger (events and file preimages) under a storage root, `<workspace>/.rerail/sessions` by default, and loads the bundled embedding model. `RERAIL_STORAGE_ROOT` and `RERAIL_MODEL_PATH` replace them: a relative value resolves against the session's workspace, the folder the coding agent runs in, and an empty one counts as unset. Hooks, `rerail events`, OMP and Pi (in process or through the daemon) and the daemon itself all resolve them this way. The daemon runs each session with the model and storage root it opened with: a hook of that session that names others, such as one run after `RERAIL_MODEL_PATH` was set or unset, or an event a hook left for a busy daemon before `rerail update`, goes to the session as it runs. A session's next start after its end, or its first event after the daemon restarts or lets it go once quiet (30 minutes, or a day while it waits on a tool call), opens it with what that hook names. Only the default root gets a `.gitignore` of `*`; a custom one may hold your own files, so Rerail leaves it as it is.

### Event ordering and edit capture

Each session has its own serialized lane, and native tool-call IDs pair edits with their results.

<details>
<summary>Ordering, restarts and per-host capture</summary>

- Pairing holds even for concurrent calls to one tool.
- Lanes are keyed by session ID and the runtime the session runs in. One agent's open, audit or delivery never holds up another, and separate databases or workspaces never share a lane, even when session IDs coincide.
- Pending calls and captured preimages survive daemon restarts.
- A call the daemon takes up only after its tool ran (the hook gave up waiting on a busy daemon) captures the file as the tool left it. In Claude Code, once the session's code rules are open, its edit is then read against the file as the tool's result says it was: an empty file where the Write's result says `type: "create"`; otherwise the text the result's line diff (`structuredPatch`) rebuilds from the file, or `originalFile` where the result has no line diff or the file no longer holds the diff's lines. Where the file changed again after the call captured it (a formatter, the next edit), the text before is rebuilt from that capture instead, and the edit takes in the later change too, as an edit whose call came on time does. An edit whose call came on time keeps its own capture: the line diff places a capture taken before the tool ran, with the diff's lines before the tool where `oldStart` puts them and a removed line, a line after an added one or the file's end where the tool's lines go; an edit whose file was put back before its result then changes nothing. A Write whose result says it made a file the call read with other text than its `content` (in the file's form, with or without a last line ending) keeps that capture: the file was removed between the call and the tool, or a formatter changed the made file before the call was taken up, and no result tells the two apart. The line diff shows each tab of the run of tabs a line starts with as two spaces; the rebuild reads it that way and puts the tabs back where the file's lines there indent with tabs. The line diff may show the file's first line without its byte order mark: the rebuild matches that line with or without the mark and puts the mark back. `originalFile` takes the file's byte order mark, and its CRLF line endings where it has none of its own; a made file's `content` is compared with the file in that form. Where the file no longer holds the diff's lines, the result has no `originalFile` and the capture is the file now, what the file held is unknown: the edit is checked over its whole file, as a shell write to a file never seen is. Where the file changed again and the result neither rebuilds the text from the capture nor places it before the tool, the edit is read against `originalFile`, an empty file for a Write that made the file, or the text the diff rebuilds from the capture; where the result says none of these, against the capture, as an edit whose result says nothing is.
- Turn checkpoints catch filesystem changes from shells or tools without explicit edit paths. They keep source fingerprints, not a copy of the source or a baseline of violations.

OMP captures pre-edit source in its awaited `tool_call` hook and submits post-edit source from `tool_result` for background evaluation. Its asynchronous `tool_execution_start` and `tool_execution_end` notifications aren't execution barriers and aren't used.

Cursor Read and Write hook phases may share a native tool-call ID but keep distinct normalized event identities. If the CLI omits prompt and response hooks, Rerail reads the host's JSONL transcript incrementally with a durable byte cursor; native prompt hooks win when present. A whole line that is no JSON, or no transcript record, is passed over and named by its number (its byte offset when the transcript cannot be read again) in the hook failure log (`rerail status`), never by its text, and the end of its turn is checked with no reply unless a reply follows it; a last line with no newline yet is read once Cursor ends it. Transcript tool-use records never become invented tool events.

</details>

### Merge Assist

Merge Assist is experimental, in [internal testing](../README.md#internal-testing), and off by default: nothing of it runs unless `RERAIL_EXPERIMENTAL_MERGE_ASSIST=1` (or `RERAIL_EXPERIMENTAL=1`) is set for the Rerail daemon and for the shell running `rerail merge-assist` ([Internal testing](internal-testing.md#merge-assist)), and then only in a repository where a person turned it on. Without the variable, `rerail merge-assist` exits 1 naming it and the operations answer `404 experimental-off`. It watches the branches and pull requests in flight and tells the person and their coding agent when their work collides with someone else's, before it merges: it compares this checkout's work, committed and not, with open pull requests the repository holds and with branches checked out in its other worktrees (recently committed remote-tracking branches when pull requests cannot be read), and reports each overlap as an in-flight conflict. An in-flight conflict is not a Git merge conflict: it is a possible one, changes within a few lines of each other that often still merge cleanly, and it says both sides are working on the same code. [docs/merge-assist-v1-build.md](merge-assist-v1-build.md) describes it, with its security model.

```sh
rerail merge-assist [status] [--repo <dir>] [--json]   # this checkout: on or off, readiness, the last scan, and its conflicts
rerail merge-assist on | off [--repo <dir>]            # the person's; off clears every checkout's conflicts, last scan and gh readiness
rerail merge-assist scan [--repo <dir>] [--json]       # find conflicts now, with open pull requests listed afresh; waits for the hook command's answer
rerail merge-assist conflicts [--repo <dir>] [--json]  # in-flight conflicts with other branches: summary, whether quiet, both hunks, and a failed hook
rerail merge-assist dismiss <conflict-id> [--repo <dir>] [--json]   # Not a conflict: the person's only action on one; waits for the hook command's answer
rerail merge-assist settings [--repo <dir>] [--json]   # the person's conflict hook for this repository
rerail merge-assist settings --hook-command '["/bin/sh","/Users/me/bin/conflict-hook.sh"]' [--hook-timeout <s>]
rerail merge-assist settings --hook-timeout <s>        # the current command's timeout; fails when none is set
rerail merge-assist settings --no-hook                 # remove the command
```

The command runs in its own process against the Rerail database, on the checkout `--repo` (or the current folder) is in, and prints the dashboard's Merge Assist page when the daemon is running. `scan` and `dismiss` wait for the conflict hook command's answer and print the status with it; Ctrl-C stops the command. Every Merge Assist operation names a checkout as the repository operations do; naming only a repository picks its main checkout. Turning Merge Assist on or off, changing its settings and dismissing a conflict are people's: each changes what reaches a coding agent or what runs on the person's machine, so `/mcp` answers them `403 agent-not-permitted`. A coding agent may read Merge Assist and its settings in its own repository, and scan only its own checkout and the checkouts inside it. The service's refusals keep their codes: `not-a-checkout` and `not-found` are `404`, `invalid-state` and `disabled` are `409`. As with every people-only operation, this holds for `/mcp`: `rerail merge-assist` runs as the person, so an agent with shell access can run `on` or `dismiss`.

In-flight conflicts ([detection](merge-assist-v1-build.md#detection) in the build document) list each conflict with a one-line summary, `<their label> (<author>) is changing <symbol or file>`, set at detection, and `(quiet)` when every contested file is a lockfile, a changelog document, generated output or under `docs/`: a quiet conflict is listed here and on the dashboard only, never told to the agent or shown in the footer. The person's only action is Dismiss (Not a conflict), and a coding agent is refused it. `settings` holds the conflict hook command per repository, kept in the Rerail database on this machine, never in a committed file. `--hook-command` sets it, a JSON array of non-empty strings run without a shell from the checkout's root on each `detected` and `closed` event, with the conflict as JSON on stdin; it may answer `{ "note"?, "status"? }` on stdout: `note` joins the agent's note, and `status` replaces the conflict's summary in the footer (Claude Code's status line, OMP's and Pi's widget) and in Codex's person's line, since Codex has no footer. `--hook-timeout` is 1 to 60 seconds, 10 by default. A failing command is recorded on the conflict and never changes delivery; the contract is in [the conflict hook](merge-assist-v1-build.md#the-conflict-hook).

Open pull requests are read through the person's own `gh` sign-in, read-only. [Privacy](privacy.md) lists what that sends.

### Scan and settings controls

An audit runs code rules at one of three scopes, in one of two independent run modes. Full-repository scanning in the daemon (`rerail scan --session`, explicit audit requests, repository audit operations) is in [internal testing](../README.md#internal-testing), and experimental: `rerail scan --session` and the audit-request and repository-audit operations need `RERAIL_EXPERIMENTAL_REPOSITORY_SCAN=1` for the daemon ([Internal testing](internal-testing.md)); `rerail scan` without `--session` ([headless scan](headless-scan.md)) needs no variable. The automatic first repository audit is a separate experiment, `RERAIL_EXPERIMENTAL_FIRST_REPOSITORY_AUDIT=1` for the runtime's process, and runs without `REPOSITORY_SCAN` ([below](#defaults-and-requested-audits)); the repository-audit operations list its result only with `REPOSITORY_SCAN` on.

#### Scopes and run modes

| Scope | Reportable code |
| --- | --- |
| `repository` | All eligible code, existing violations included; for diagnostics. |
| `touched-files` | Whole touched files, existing violations included. |
| `ai-output` | Added or changed lines, from captured pre-edit source. Untouched regions report nothing. |

- **`steer`** run mode records results and sends violations of `steer` and `block` rules to the agent; `log` rules' violations are only recorded.
- **`log`** run mode records the same with no conversation output.

Nothing is acknowledged, baselined or suppressed as already seen: changing relevant source can raise the same violation again.

An audit someone asked for (`rerail scan --session`, an audit request, the first repository audit) is recorded with `origin: "scan"`; the audits of a session's own edits are `ongoing`. A scan finds what the checkout already holds, so the dashboard, `violations_list`, `rules_activity` and the sessions' counts leave it out: its violations are not the session's (no violation card, not counted as logged or steered) and it is no run of its rules. `rerail scan --wait` prints its run ids; read its findings with `GET /api/audits?auditId=<run id>`, or every scan with `?origin=scan`.

#### Steer strategies (experimental)

The workspace's `steerStrategy` ([internal testing](../README.md#internal-testing)) sets how a code-rule steer reaches the agent: `message` (default), `subagent` or `rewind`. It needs `RERAIL_EXPERIMENTAL_STEER_STRATEGIES=1` for the process running Rerail's runtime; otherwise every steer is a `message`.

<details>
<summary>What each strategy does</summary>

The runtime process is the daemon for OMP, Claude Code, Codex and Cursor, and the agent for a Pi session running Rerail in process.

- **`message`** (also how older saved settings read): a separate message.
- **`subagent`**: the same, ending with an instruction to delegate the fix to a subagent (`rerail_fix` in Pi, registered by Rerail; `task` in OMP; `Task` in Claude Code and Cursor; `spawn_agent` in Codex) and stay on task.
- **`rewind`**: if an edit's own check steers before its tool result is answered, every file the call captured returns to its preimage (created files deleted), all or none. The steer goes into that tool result, saying what was restored and that the edit must be redone following the rule. The rollback is audited in `log` mode, so the restored file steers nothing on its own.

`rewind` falls back to `message` when the preimage was unreadable, the call didn't capture the file, the edit was read against anything but what the call captured (a call that reached Rerail only after its tool wrote the file is read against what the tool's result says the file held, or over its whole file), or the steer came after the result was answered (a one-shot hook waits a second). Ledger `delivery` entries record each steer's `strategy`, plus a rewound edit's `toolCallId` and `rewound` paths.

</details>

#### Defaults and requested audits

Rerail audits a repository only when asked, and user-requested scans are `log`-only.

<details>
<summary>Runtime defaults and the first repository audit (experimental)</summary>

`RerailRuntime` accepts ongoing `auditSettings: { scope, mode, steerStrategy }`; `NativeCodeRuleEnforcer` accepts `scope` and `mode`.

With `RERAIL_EXPERIMENTAL_FIRST_REPOSITORY_AUDIT=1` set for the runtime's process, Rerail runs one independent `log`-mode full-repository audit the first time it sees a canonical workspace in local storage. Once it completes, it is never repeated there; an interrupted one runs again at the next session, and a failed one only when it could now come out differently (the compiled catalog changed, or it failed only on files read in part). User-requested scans cover the whole eligible repository or the tracked, staged and untracked files in the current Git diff.

</details>

#### How AI-output scope finds changed lines

AI-output scope diffs source, not violation IDs: it compares each edit with pre-edit source captured at the host's tool-call boundary. A new file is entirely generated. A file Git wrote is no edit at all, whichever session ran the command, and neither is one changed while none of the session's tool calls ran.

<details>
<summary>Fallbacks when no pre-edit source was captured</summary>

Without a boundary (a shell write, an `apply_patch` of a Codex before 0.124, which runs no hook for it), Rerail uses the file's last-seen text this session (from the most recently changed 64 MB). For a file Git lists as modified or untracked when Rerail first sees it (`git ls-files --modified --others --exclude-standard`), that is the text it held then, up to 8 MB of such files per session. Else it uses the file's Git index or `HEAD` blob. Each counts only if its SHA-256 matches the pre-change file. Blob reads never fetch a partial clone's missing objects.

If nothing matches, the edit reports its whole file, as `touched-files` does, until Rerail has seen the file change in the session. Parsing and cross-file query context may exceed reporting scope. Source, parse and match caches are incremental; repository scans stream bounded batches through a separate native workspace.

</details>

<details>
<summary>What counts as Git's write</summary>

- a file that now holds exactly its `HEAD` blob after anything but a commit moved `HEAD` (a checkout, switch, pull, merge, rebase, reset), or with `HEAD` where it was (`git restore`, `git stash`);
- a file that now holds exactly the blob a branch or remote-tracking branch has at its path (`git show origin/main:path > path`, `git checkout main -- path`, `git restore --source main path`), unless that branch's tip is a commit made since Rerail last looked;
- a file a move removed;
- the files a merge or rebase wrote when it stopped on a conflict (a later edit to one is an edit, even if the file still holds its side of the conflict);
- a new linked worktree's files.

A file written and committed in one command stays an edit, measured from the tree before the commit. One written in the command that moved `HEAD` is measured from what Git wrote. Rerail goes by bytes: any write that leaves a file exactly as a branch has it counts as a restore, and a restore from a tag, a stash or another commit (`git show HEAD~3:path > path`) is an edit.

</details>

<details>
<summary>What counts as the session's own write</summary>

A session's walk finds that a file changed, not who changed it, so it goes by the file's timestamp, and by its folder's for a file removed. An agent writes only through its tool calls, so each session notes when each of its calls ran, whatever the tool, including those answered while its code rules were still opening. Codex runs no hook for `apply_patch` before 0.124, so until a Codex session's hooks show a call that names the files it writes, the session counts its whole turn, from your prompt (or, after a daemon restart, its next tool call) to the turn's end, as one call; once they have, across daemon restarts too, it counts only its calls, as every other agent does. A change stamped while one of them ran is the session's own. Any other is another writer's (another session, your editor, a process a command left running in the background): it steers nobody, and the session's next shell edit of the file is measured from what that writer left; where the session had changed the file, the change is recorded in Log with no generated lines. When two sessions' calls ran at once, both take a change made then, so a Codex session in the middle of a turn takes another session's change too; but when one of them was an edit tool's call that named the file and finished without failing, only that session takes it, as its result checked it. In another of the repository's worktrees, a change is the session's own only when the call that ran as it was written ran in that worktree, by the folder the hook names ([Rule scoping](rule-scoping.md)); one no session made there is recorded once, in Log, as the repository's. A call whose result never comes (one you interrupted) counts as running until the turn or the session ends; a subagent's, until the main agent's next stop after its own.

</details>

#### Delivery

OMP and Pi deliver steers in the background; polling hook hosts get buffered violations at their next event.

<details>
<summary>Revisions, superseded steers and failures</summary>

Results carry source revisions: empty checkpoints keep buffered violations; relevant source changes invalidate them.

A newer edit drops a steer still queued for its file. In AI-output scope it also reports the lines generated since, as it does for an earlier edit it superseded before evaluation. An unseen violation therefore arrives once if still present, never if fixed. A shown one isn't repeated by edits elsewhere in the file.

Delivery is not an audit: it has no acceptance callback, acknowledgement persistence, retry chain or exactly-once guarantee. An audit returns violations and execution failures, never `unknown`. Unreadable sources, unavailable generated ranges, missing capabilities, exhausted budgets and evaluator errors go to `audits`, never the conversation. `audit_requests_create` requests an audit; `GET /api/audits` pages records.

</details>

#### Rules written in .rerail

A pack's rules written in `.rerail` ([pack format](pack-format.md#rules-written-in-rerail)) run through a separate
engine path: the engine reads the checkout's files from disk and runs the rules over all of them, in a process of its
own that each repository keeps while a session works in one of its checkouts, and that all its checkouts (the main
one and each worktree) share.

| When | What runs | Recorded as |
| --- | --- | --- |
| A checkout's rules open in a session | Every active `.rerail` rule over the whole checkout, in the checkout's engine session: its first run. `rerail scan` makes no edits and starts no engine session. | Nothing; its findings go to no one. |
| A session writes a file in the scope of a `.rerail` rule | The session's run after the write, which reads again only the files changed since its last run and reruns only the cross-file work they reach. | An audit of its own (`ongoing`), separate from the edit's JSON audit. |
| `rerail scan`, an audit request, the first repository audit | Every active `.rerail` rule, beside the JSON rules. | The same audit as the JSON rules; it finishes when both have. |
| A session's tool call, where conversation rules run | The session's `.rerail` rules that read tool calls (`.scope tool_calls`), over that call alone, before the call's answer. | A delivery at the call, as a JSON tool-call rule's match is; no audit. |

- **Steering.** An edit's answer waits for its `.rerail` check as it waits for its JSON check (a hook up to 1 second,
  OMP and Pi up to 10) where the checkout's last check ended within that wait, and the check's findings steer in it:
  those in the lines the session wrote (`ai-output`) or in the whole written file (`touched-files`), and a finding the
  write caused in a file it did not write, which the run before it, of the same rules, did not have and could have
  had (its rule ran there). After a cold run (the checkout's first, or the first of rules just changed) the session
  runs one check with nothing changed to measure what a check costs; until it ends, an edit's answer does not wait.
  Where the last check took longer than the agent's wait (the Django pack's check on a medium application takes about
  4 seconds, so a hook does not wait for it), the edit's answer goes on without it, so a slow check never keeps the
  session's answers from waiting for the JSON checks. The turn's end waits for such a check instead, unless it waits
  behind a cold run: a hook's stop, and the end of an OMP or Pi agent's run, up to 15 seconds for the turn's checks
  together. A check that ends later steers at the session's next boundary, as a late steer does. Findings of a rule
  in `log` mode are recorded only.
- **The first run.** A checkout's rules wait to open for the session's first run, and the check that measures it, for
  at most 5 seconds, and only where no other `.rerail` run is going on or waiting (another worktree's, an audit's);
  that wait runs beside the checkout's first Git read rather than after it. On a larger checkout, or behind another
  run, the first run goes on after the rules open, and edits made meanwhile are checked once it ends, their steers
  late. After a change to the checkout's `.rerail` rules (a rule turned on or off, a pack updated)
  the session runs the new rules in the background, and the user prompt that read them waits for that run and its
  measuring check for at most 5 seconds, so the next edit is checked warm; the first check of them reports no finding
  in another file as the edit's. One run at a time per checkout: writes made while one goes on share the next.
- **Where a check is not made.** A file whose text on disk is not what the session wrote (another writer changed
  it) waits for a run over the whole checkout, once it has had no write for 10 seconds or the agent's turn ends; so
  do every write's files when the checkout's session is lost (its process ended, a run of it failed, or ended by the
  sessions' shared memory budget where what it held does not fit again), for as long as a session works in the
  checkout. Such a run's findings steer at the session's next boundary. A session lost to a failed run starts again at
  the session's next tool call, whether or not the rules changed, once for the same rules until one of its runs
  completes. One the memory budget ended starts again at its next check's turn, or at a tool call, where the most it
  ever held fits, once for the same rules until they change.
- **Rules too large for the checkout.** A session's run stopped at its deadline or its memory loses the session for
  those rules until they change or the daemon starts again: each later check of them there ends at once as not
  checked, a `budget-exceeded` coverage gap of each rule that says which budget its run passed and how to raise it, and
  no run over the whole checkout is made for them either, since it would read the checkout cold with them too. Where
  that was the session's first run, every other checkout of the same repository (each worktree) skips its first run
  of those rules the same way, saying which checkout's run passed the budget; `daemon.log` says so once. The stop ends
  the repository's process for its other checkouts too, as a run that failed in it does: each starts another at its
  next check, which reads that checkout cold.
- **Worktrees of one repository.** Every checkout of a repository (those sharing its Git folder: the main checkout and
  its worktrees, such as the ones Claude Code makes for subagents) runs in one process, each run naming its checkout.
  The engine keeps what it read of each file by the file's path in its checkout and its content, so a new worktree's
  first run evaluates only what differs from the checkouts run before: on a 1,769-file TypeScript repository the
  TypeScript pack's first run of a new worktree took 1.5 seconds there, against 113 in a process of its own, with the
  same findings. Each checkout's checks still go by its own runs: an edit's check compares with that checkout's last
  run, and writes in two checkouts are two runs. A clone of its own is another repository, with a process of its own.
- **A checkout removed.** A check or run of a checkout whose folder is gone by its turn in the queue below (a coding
  agent's worktree removed once its work was done, as Claude Code removes a finished subagent's) starts no process
  and fails none of its rules: its audit ends `interrupted`, with one failure saying the checkout was removed, and
  the checkout stops using its repository's session process, which ends where no other checkout uses it. A run the
  removal cut short ends the same way. A removed checkout's place in an idle process goes when the queue next starts a
  turn, and the process with it where it was the last.
- **What a session holds.** Between checks a repository's session process keeps, for each rule program it ran (a pack's
  rules run as several programs), each file's rows (512 MB at most; past that, the programs a check runs first stay,
  and a program no check has run lately goes first) and the cross-file relations it derived, in memory of their own.
  So it holds about what one program's run needs plus what it keeps, not every pack's run at once, and a check after
  an edit reads and evaluates only the files the edit changed.
- **Worktrees inside the checkout.** The list of the checkout's files that rules read (whether an import's target
  exists, which `package.json` a file belongs to) leaves out every folder below it that is a checkout of its own: one
  holding a `.git` entry, such as a subagent's worktree Claude Code adds under `.claude/worktrees/`, a clone or a
  submodule. Adding or removing one changes nothing the next check reads, so that check still evaluates only what
  changed. Rerail 0.2.4 listed their files too, and re-evaluated every file after each such change.
- **Budgets.** The session's first run, and its first run of rules it has not run before, may take the `.rerail`
  runner's default deadline, a run after a write 5 minutes, and a run over the whole checkout after edits 5 minutes. A
  session past its deadline or its memory is stopped and lost. A scan's run takes the runner's default deadline, since
  no agent waits for it.
  `RERAIL_RR_DEADLINE_MS` replaces all of them. The daemon's `.rerail` children share half the machine: every run
  over a checkout, every session's check and its first run take turns in one queue, one child computing at a time. Rules whose findings depend only on the edited file are the exception: they are checked on that file alone, in single-thread workers of their own outside this queue (a quarter of the cores, at least 1 and at most 4; `RERAIL_RR_LOCAL_WORKERS` replaces that). They wait for no whole-checkout run and no other checkout's check, and a cross-file pack that passes its budget does not stop them.
  A session's check after a completed run of its rules goes before every run that reads a checkout cold (a first run,
  a run over the whole checkout after edits, a scan's run), so a ready checkout's check waits only for the turn going
  on. No run waits in the queue longer than its own deadline: one whose turn has not come by then starts no process
  and records each of its rules as not checked, saying how long it waited behind how many runs, so every check's audit
  ends within its wait and its deadline. An edit check that missed its turn, or whose worker or run failed, is checked
  again without another write of the file: a file-local check keeps its place in the queue and is checked there, and
  an attempt that fails again waits for the agent's next turn end. A check stopped at its own time or memory limit is
  not run again.
  A native edit check that throws runs again at the next event or turn end. If a batch reaches its 60 s deadline,
  Rerail retries each edit separately. A second timeout stops only the edit that timed out alone. If rules change
  during a check, the new rules check the latest edit, including sources whose package facts the edit changed.
  If another writer's change makes a warning stale before or after it enters the queue, `touched-files` checks
  the current file on disk. In `ai-output`, the next reading of the rules or the end of the turn checks the
  agent's surviving lines on disk. A log audit reports the other writer's change separately.
  If a `.rerail` rule file changed since Rerail read it, the check waits for the next reading. It then runs the
  current rules. A rule edited by hand under `created-rules/` may still need a daemon restart. The check reports
  lines written since the oldest unreported edit, once the file on disk holds them. Where another program changed
  the file before or during a check, the end of the turn checks the agent's lines the file still holds. A tie's
  warning, which a check in another session found, is kept the same way in each session it reaches: one dropped
  before the agent read it is checked again at the next event or turn end. A session that still owes an earlier
  warning of the same file keeps that one alone: the tie's can then be said twice, or not again once dropped
  (#1903). At turn end,
  the wait for checks that can steer includes the session's queued file-local checks.
  The children's memory together is bounded (`RERAIL_RR_MEMORY_MB`, half the
  machine's by default, which also bounds each child on its own; past it, the session no check used for longest and
  none is using or waiting for now is ended, and one a check waits for only once every other is). Each child's engine
  has `RERAIL_RR_THREADS` threads, half the cores by default. `RERAIL_RR_QUIET_MS` replaces the 10-second quiet period.
  A run stopped at a budget gives each of its rules a `budget-exceeded` failure that names the setting to raise, a
  coverage gap that fails no audit by itself, and the status line counts such rules (`N rules over budget in this
  checkout`); the other rules' results stand. Rerail then turns those rules off in every checkout of the repository,
  across restarts, until the budget is raised, their files change or you choose Try again in the dashboard; the
  dashboard and the status line (`N rules turned off by Rerail: over budget`) show them, and the agent of a session
  whose edits they did not check is told once per stop, and asked to tell you
  ([troubleshooting](troubleshooting.md#the-status-line-says-n-rules-turned-off-by-rerail-over-budget-or-a-rerail-check-says-not-checked-)). Each stop, each session ended for memory and each run that waited past
  its deadline is written once to `daemon.log`, with the checkout and the figures. `RERAIL_RR_STORE=checkout` keeps the
  engine's on-disk store of the checkout between runs over the whole checkout: faster on a small project, slower and
  heavier on a large one.
- **Reading the rules.** Rerail reads what a pack's `.rerail` rules say when it loads the pack, on every core
  (`RERAIL_RR_THREADS` replaces that), and waits at most 5 minutes for that; the runs' deadline does not change it,
  `RERAIL_RR_DESCRIBE_DEADLINE_MS` does. It keeps what it read, so only the first load of a pack version takes that
  long. The daemon reads them off the thread that answers hooks, two children at a time: a file not read yet is left
  out as still being read, only a session whose own rules it is waits for it (its tool-call rules included), and every
  other session, the dashboard and `/healthz` go on. A command (`rerail scan`, the rule commands) waits for the read. A
  pack whose rules take longer is left out, with a message that names the limit. In the daemon such a read is tried
  again after 5 s and after 30 s; after that, or after a stop at its memory budget, a file the engine was stopped on is
  not read again until it changes. Whether a rule file or a file it includes changed is told by reading only a regular
  file of at most 1 MiB, without blocking, so an include that is a pipe holds nothing up.
- **Daemon memory.** The engine's parsers run inside the daemon, so the daemon watches its own resident memory against
  a ceiling: half the machine's, or `RERAIL_DAEMON_MEMORY_MB`. Past it the daemon restarts, saying why in `daemon.log`,
  and is ended if the restart has not brought it back under within 10 s or it grows a quarter past the ceiling first.
  A JSON code rule check whose engine call takes more than 60 s is given up, its workspace closed so other
  repositories' checks go on, and its audit recorded as failed; a `.rerail` run keeps the deadlines above.
- **Which files.** A `.rerail` run reads the files Git lists in the checkout (tracked, and untracked ones Git does
  not ignore), leaving out the built-in folders Rerail's own walks never enter (`node_modules`, `dist`, `build`,
  `target`, `vendor`, `coverage` and the rest in the [reference](code-rule-dsl-reference.html#files-read)) at any depth,
  even when Git does not ignore them. It reads no file Git ignores, even where the repository's audits are set not to
  follow `.gitignore`, and no file named like one holding secrets ([what a coding agent may read](#what-a-coding-agent-may-read)).
  Findings in a checkout nested in this one are left to that checkout's own rules.
- **Options and fixes.** A rule runs with the values the repository's settings give the options it reads; rules given
  the same values share one run, and each other set of values takes a run of its own in the same process. A finding of a rule that offers a fix carries it, and its steer shows it as a suggested fix, as a JSON
  rule's does.
- **Rules of several documents.** A rule written as several `.rerail` files of one id, one a language (its `parts`),
  runs each of them in the same run; a write starts a run when any of them takes the file, and every finding is the
  rule's, under its id, mode and settings.
- **Tool calls.** A rule that reads tool calls runs at each call of a session where conversation rules run, in a
  process of its own that reads no file of the checkout, within 30 seconds (`RERAIL_RR_DEADLINE_MS` replaces it). It
  waits for no other `.rerail` run. A call it cannot be found at starts no process: one of a tool it does not read, or
  without a string at any argument it reads (a Read or an Edit, for a rule that reads only a `command`). Each finding
  steers at the call, every time; a run that fails steers nothing and says why in the daemon's log.

#### Command reference

OMP and Pi expose these natively, with slash-completion descriptions; Claude Code and Cursor as user-level prompt commands; Codex as `$rerail-*` skills.

| Command | Interaction |
| --- | --- |
| `/rerail` | Whether Rerail is on here, rule count, steers this session, dashboard link and all commands. |
| `/rerail-manage` | Open the dashboard Overview for this repository and checkout. |
| `/rerail-create` | Create or tune a rule in your words, or from suggestions. See [docs/writing-rules.md](writing-rules.md). |
| `/rerail-start` | Start in this checkout and its worktrees, attached to the session; runs set-up's questions first if needed. |
| `/rerail-stop` | Stop recording, evaluation, steering and daemon autostart here and in its worktrees. |
| `/rerail-update` | Install the newest version. |
| `/rerail-uninstall` | Asks whether to uninstall and keep your data (`rerail install --remove --keep-data`) or remove everything (`--remove --delete-data`). |
| `/rerail-help` | Same as `/rerail`. |
| `/rerail-show-me` | One-minute demo: the agent breaks a demo rule, is steered and fixes it. |
| `/rerail-bug-report` | The agent reads a support bundle to tell an engine bug, a shipped-rule bug or your rule's bug. |

<details>
<summary>Command details</summary>

- **`/rerail`**: rendered by `rerail session`; Cursor gets the repository-level form.
- **`/rerail-manage`**: the same link the footer's rule count carries.
- **`/rerail-create`**: suggestions come from sessions (`rerail rules evidence`) and written standards. Following `skills/rerail-create`, the agent drafts each rule in `.rerail` and tests it (`rerail rules test <rule.rerail>`). Suggested rules that pass and rules you ask for are read back and, on your yes, written as files in the repository's `.rerail/rules/`. Each runs as it is set at once. It also tunes misfiring rules (updating an existing rule kept on this computer or creating an edited copy of a By Rerail rule via `rerail rules add`), and changes where a rule applies (its scope only, a shipped rule's as your copy, without the full review).
- **`/rerail-start`**: OMP and Pi ask set-up's questions via their picker; Claude Code and Cursor as text.
- **`/rerail-stop`**: the shared daemon keeps running; the reply names `rerail daemon stop`, run in a terminal.
- **`/rerail-uninstall`**: asks the uninstall's one question through the agent: uninstall and keep my data, saying where it stays, or remove everything, with the `--dry-run` output of what that deletes. The agent runs the flag of the answer given, never a default. OMP and Pi ask via a native selector, then confirm removing everything after showing that output; Claude Code doesn't pre-approve either removal.
- **`/rerail-show-me`**: `rerail show-me` adds rule `local:rerail-show-me`, scoped to `rerail-show-me.js`. The agent writes that file breaking the rule, is steered, and fixes it. `rerail show-me --cleanup` removes both (a concurrent demo elsewhere keeps the rule). It needs Rerail on and set up, never starts or sets up Rerail, and touches only what it wrote. The steer stays in History.
- **`/rerail-bug-report`**: following `skills/rerail-bug-report`, the agent first searches the issues on neralabs/rerail, open and closed, and when one matches says what it holds and offers to add to it. If none does, it reads `rerail support-bundle` output (allowlisted, scrubbed diagnostics). It fixes your rule via `/rerail-create`'s Tune. Otherwise it checks the bundle with you and offers a filled-in issue, or files it if asked. Nothing is sent without you ([what the bundle holds](troubleshooting.md#reporting-a-problem)). Claude Code pre-approves the bundle's fixed invocations, `rerail version`, `rerail update check` and `rerail rules test`; `--output`, `rerail rules add`, filing and commenting ask first.

</details>

#### Testing and adding a rule draft

A draft is `{ kind, rule, folder?, cases: { caught: [...], passed: [...] } }`. `rerail rules test --help` prints the format; [Writing rules](writing-rules.md#testing-a-draft) explains each field.

- `rerail rules show <rule id> [--repo <dir>]` prints a rule as a draft: one of yours, one of this repository's own rules in `.rerail/rules` (pack `worktree`, as `rerail packs list` lists it), or a By Rerail rule as this repository runs it (the option values and mode the repository's settings give it, not a checkout's). A rule written in `.rerail` (yours, a pack's, or this repository's own) is printed as its file's text, which `rules add <file>.rerail` takes back. A note on stderr, so stdout saves as a draft file, says where saving changes it: your rule here and in which other repositories, or that it is not added here; for a repository's own rule, that it changes in its file and, until approved, runs in Log; for a By Rerail rule, your copy, the copy this repository already has, or that the rule is not added or is off here (a copy would run on).
- `rerail rules test` validates a draft, runs its cases and a repository pass over the folders `rules add` would add the rule at, and writes nothing. It says where `rules add` would refuse the draft, a draft without a `title` included; a repository's own rule file on its own is checked as it loads, with no title needed. Given a `.rerail` rule file, it runs the tests the file carries (`.test ... .end`) against the `.rerail` rule library the package ships, then the same repository pass through the `.rerail` runner.
- `rerail rules add` updates an existing rule kept on this computer in place, or stores an edited copy (`<id>-copy`) of a By Rerail rule added where the original is in this repository (turning the original off there; [copy on edit](rule-scoping.md#coding-agents)). Brand-new custom rules are refused (`new-rules-in-repo`) and belong in `.rerail/rules/`. It refuses a rule without a `title`, the rule in your own words that the dashboard lists it by. `rerail rules add <rule>.rerail` does the same for a rule written in `.rerail`: its `.policy` id is its id, it needs a `.description`, a `.test` block that fails refuses it, and it has the limits a pack's `.rerail` rule has ([writing rules](writing-rules.md#testing-a-draft)).
- A rule that Rerail can run takes effect at once, whether you or a coding agent runs `rules add` ([coding agents](rule-scoping.md#coding-agents)).

<details>
<summary>Test output and add details</summary>

- When the engine is unavailable or an experimental feature is off, `rules test` says why no tests ran and exits 1. With `--json`, `ok` is `false`, `valid` is `null`, and `error` gives the reason.
- If the compiler stops at an unsupported language or feature in a JSON code rule, `rules test` says why no tests ran and exits 1. With `--json`, `ok` is `false`, `valid` is `null`, and `inactive` gives the code and reason. The compiler stops at its first error, so this report does not say whether the rest of the draft is valid.
- When a JSON code rule from an installed pack, `.rerail/rules/`, or your library uses an unsupported language feature, `rules show` gives the compiler's reason on stderr and keeps the draft on stdout.
- After updating a library rule or saving an edited pack copy that uses an unsupported language feature, `rules add` gives the same reason on stderr. Stdout and the exit status stay the same.
- A case some clause couldn't check (say, unparseable) shows `not checked (<reason>)`, never passed.
- The pass lists files the rule couldn't check and counts in-scope binary files, which no rule reads.
- Text output shows the first five matches and files; `--json` shows all. Path and `file`-query matches have no line.
- A bare rule document, such as `.rerail/rules/<name>.json`, gets validation and the repository pass only.
- A `.rerail` rule file, in the new rule language: `rules test` runs the tests it carries (`.test ... .end`) against the `.rerail` rule library the package ships, and reports each as passed or failed (`--json`: `tests`, every test with its failures and findings). Its repository pass has a draft's fields; what the runner could not check is named for the rule as a whole (`repository.unchecked.unattributed`), and a run stopped past its deadline or memory budget lists no match and says why (`repository.notCompleted`). A failed test, a stopped run, or a file with no tests exits 1.
- A `.rerail` file's `.engine "<version>"` is the Rerail it was written for. `rules test` and `rules add` refuse a file declaring a newer version than this Rerail's engine (`requires Rerail engine <version> … upgrade Rerail`); one declaring an older version runs, with a warning. A file without `.engine` runs; the `rerail` pack's `rr-engine-version` flags it, as it does an older version (`RR408`, `RR407`). What else 0.3.0 changed in `.rerail` is in [writing rules](writing-rules.md#engine-version-header-and-migrating-02x-rerail-rules-to-030).

`rerail rules add` sets the repository up with only that rule if needed. A rule already added here stays where it is when the draft names no `folder`; `"folder": ""` widens it to the whole repository. It never replaces a rule shipped by Rerail. Your copy of one takes no `folder`. It is refused where the repository does not add the original, and where your copy of it is already added; `rules show` names that copy, the one to change. Your copy made for another repository is refused where its original runs and the copy is not added, since both would steer.

</details>

The repository pass shows file lines to the agent, so it skips hidden files, secret-like names, nested checkouts and files Git ignores.

<details>
<summary>Exactly what the pass skips</summary>

- hidden files and folders (`.env`, `.ssh/`, `.github/`, any name starting with `.`);
- secret-like names: `*.pem`, `*.key`, `id_rsa*`, `credentials`, `credentials.*`, `credentials-*` or `credentials_*` data files like `credentials-prod.json` (not source like `credentials-helper.ts`), `secrets.*`, `*.tfstate`, `service-account*.json` and the rest of `SENSITIVE_FILE_NAMES` in `src/engine/path-boundary.ts`;
- a nested checkout of its own;
- files Git ignores.

It never follows symlinks; this is enforced in code, not instructions. Tracked files are never ignored. Turning Follow .gitignore off (dashboard Settings or `/api`; agents can only turn it on) lets the pass read ignored files; hidden and secret-named files have no such grant. Unreadable ignore rules make the pass refuse. The report counts skipped files and folders without names (`repository.leftOut`), so a rule about them shows why it matched nothing.

</details>

#### Starting and stopping

Rerail is off in every repository until started. Rules belong to the repository; on/off belongs to each checkout. State lives in `~/.rerail/rerail.sqlite`.

- `rerail start --repository` and `rerail stop --repository` (or the dashboard) act on every checkout.
- Stopping applies immediately in OMP and Pi, and before the next one-shot Claude Code, Codex or Cursor hook. It survives restarts and keeps history, rules and the shared daemon.
- `rerail start --cursor-cloud` is for a Cursor cloud agent's VM only ([below](#cursor-cloud-agents)).

<details>
<summary>What stopping does, inheritance and the footer</summary>

A stopped checkout records nothing, runs no rules and delivers no guidance. Its Claude Code, Codex and Cursor hooks never start the daemon, but each one still asks a running daemon whether Rerail is on in the checkout, and so does the Claude Code status line. A busy daemon gets up to 2 s to answer (on Windows up to 4 s: 2 s for its engine to prove itself over its pipe, then 2 s for the answer; a hook first waits up to 30 s for a free instance of that pipe while every instance is taken, so beside a daemon hung for good each hook of a stopped checkout waits about 30 s); past that, or with no daemon running, the hook reads the database itself.

A checkout without its own value inherits from the nearest containing checkout of the same repository with one, else the repository. Starting or stopping a checkout reaches the checkouts inside it, which follow it again.

In a repository not set up, `/rerail-start` (or `rerail start`) runs set-up first. It recommends packs, adds those you confirm (a language pack at its matched folder, a repository pack for the whole repository) and starts. A started repository that isn't set up records sessions but runs no rules.

The Claude Code, OMP and Pi footer is not shown in a stopped checkout, or one Rerail was never started in. With a daemon running, it shows `R E R A I L ○ not set up · rerail start` in a started repository that isn't set up. A session of any coding agent started in a Git repository Rerail was never started, stopped or set up in says `Rerail ○ off in this repo · /rerail-start turns it on · /rerail-stop hides this note` once (Codex: `$rerail-start`, `$rerail-stop`); Cursor, which shows nothing from a hook, asks the model to begin its first reply with it. `/rerail-stop` records the checkout as stopped, which hides the note; one you stopped stays silent. `/rerail` and `rerail status` report the checkout's state.

</details>

##### Cursor cloud agents

A Cursor cloud agent loads only its repository's own `.cursor/` files (`.cursor/hooks.json` and `.cursor/commands/`), never `~/.cursor/hooks.json` or `~/.cursor/commands/`, and fires no `sessionStart` or `sessionEnd`. `rerail start --cursor-cloud [--repo <dir>] [--database <file>]` prepares its VM: it starts Rerail in the checkout as `rerail start` does, writes Rerail's hooks for all 8 Cursor events into `<checkout>/.cursor/hooks.json` and Rerail's `/rerail-*` command files into `<checkout>/.cursor/commands/` with this VM's node and Rerail install (other hook entries and non-Rerail command files stay untouched), keeps every managed file out of Git (listed in the clone's `info/exclude`, or marked `--skip-worktree` where the repository tracks its own), marks the VM as a cloud VM (`cursor-cloud.json` beside the database), and waits until the daemon answers. It opens no session: the agent starts its own, and Rerail records it from the agent's hooks. Run again, it changes nothing. In a repository that is not set up it exits 1 and writes nothing for Cursor. It refuses on Windows, and it is not for a local Cursor, whose hooks and commands set-up already writes.

It is meant for `.cursor/environment.json`, whose `install` runs once per Build and `start` on every agent boot:

```json
{
  "install": "npx -y @neralabs/rerail@latest setup --agents cursor --repo \"$PWD\" --allow-sessions --answer pick-myself --packs <pack@version,...> && ~/.rerail/bin/rerail start --cursor-cloud",
  "start": "~/.rerail/bin/rerail start --cursor-cloud"
}
```

#### Scan and settings from the terminal

`rerail scan` and `rerail settings` take flags. Outside the coding agent, name the session; Rerail never guesses the latest. Without `--session`, `rerail scan` is a different command, a checkout scan in its own process with no daemon or session: [Headless scan](headless-scan.md).

```sh
rerail settings --session <session-id>
rerail settings --session <session-id> --scope touched-files --mode log
RERAIL_EXPERIMENTAL_STEER_STRATEGIES=1 rerail daemon start   # experimental: the daemon honours the strategy
rerail settings --session <session-id> --steer-strategy rewind
rerail scan --session <session-id> --scope repository --wait
rerail scan --session <session-id> --scope git-diff --wait --json
```

| Exit code | Meaning |
| --- | --- |
| `0` | Submission/completion succeeded. |
| `1` | A request or execution failed or was interrupted. |
| `2` | The wait expired while the scan remained queued/running. |

<details>
<summary>Waiting, output and where to look</summary>

Without `--wait`, the request prints immediately. `--wait` polls up to ten seconds and prints the latest state; `--json` prints the structured record.

Findings alone don't turn successful execution into a failure. Read outcomes by the reported run IDs, with `GET /api/audits?auditId=<run id>`; the dashboard does not show scans. The Rerail home's daemon serves every recorded session, so the commands work from any directory.

</details>

#### Who wrote a file

A program that writes files for a coding agent (a code generator, a formatter daemon, a dev server) can say which agent they are for, so a steer about them reaches that agent. In a Claude Code or Pi agent's shell, `RERAIL_SESSION_ID` names the session; elsewhere pass `--session`.

```sh
rerail provenance claim src/generated/api.ts            # the agent whose shell runs it
rerail provenance claim --session <id> --agent <subagent-id> --until <epoch-ms> <path>...
rerail provenance dispatch --session <child-id> --by <parent-id>   # a launcher that does not pass RERAIL_SESSION_ID on
```

A claim covers changes from a minute before it on, until `--until` when given. It adds the agent among the agents that may have made a change; it never takes a change from the agent whose edit tool or command wrote the file by name.

#### Audit settings and scan operations

The dashboard has no page for audit settings or scans: `rerail settings`, `rerail scan` and the operations below read and change them. Its **Sessions** page shows transcript events.

The default is automatic `ai-output` audits in `steer` mode with the `message` strategy: an edit hears only about violations in lines it added or changed. `--scope touched-files` reports whole edited files.

<details>
<summary>Operations, ownership and scan scope</summary>

| Operation                   | HTTP surface                                       |
| --------------------------- | -------------------------------------------------- |
| Effective settings          | `GET /api/sessions/{sessionId}/audit-settings`     |
| Save defaults               | `PATCH /api/sessions/{sessionId}/audit-settings`   |
| Request an audit            | `POST /api/sessions/{sessionId}/audit-requests`    |
| Inspect requests            | `GET /api/sessions/{sessionId}/audit-requests`     |
| Repository audit index      | `GET /api/repository-audits`                       |
| Filtered audit entries      | `GET /api/repository-audits/{auditId}/entries`     |

**Ownership and activation.** Defaults belong to the canonical workspace checkout and are shared by its sessions. They are not shared by other worktrees, conversations, workspaces or a machine-wide preference. Checkout settings are never silently promoted. Rules belong to the repository, so another transcript database doesn't share them ([Rule scoping](rule-scoping.md)). Effective settings name their workspace and storage location.

The default ignores what the rest of an edited file already broke. Saved settings keep their scope. Changes apply to later automatic evaluations, running sessions included, never to a running evaluation or recorded results.

With `RERAIL_EXPERIMENTAL_FIRST_REPOSITORY_AUDIT=1` ([internal testing](internal-testing.md)), each repository gets one automatic full-repository, `log`-only audit at its first session, never repeated; without it, none runs. A later user-requested scan becomes the repository's latest audit without changing saved defaults. History filters never change evaluation settings.

**Scope and outcomes.** Explicit repository scans cover the whole eligible workspace, skipping Rerail's built-in ignored folder names (`node_modules`, `dist`, `build`, `target`, `vendor`, `coverage` and the rest in the [reference](code-rule-dsl-reference.html#files-read)) at any depth even when Git does not ignore them (a headless `rerail scan` lists skipped non-VCS folders with non-ignored files in `skippedFolders`; see [Headless scan](headless-scan.md#the-report-rerailscan1)). Git-diff scans take tracked, staged and untracked changed files at request time; an empty diff fails rather than scanning everything. Automatic AI-output evaluation keeps using captured preimages and changed ranges.

</details>

#### Budgets and coverage gaps

Full-repository work is capped by a five-minute execution budget, a 100,000-file or 512 MiB aggregate source ceiling, and 32-file/1 MiB native batches. Hitting a cap fails the scan with one summary failure, always listed.

- A **coverage gap** is a rule that still runs out of work on a file: not an execution failure.
- A **blind file** is one every rule failed on.

<details>
<summary>Per-file failures and large files</summary>

A single file may use the policy engine's 32 MB source allowance. Unreadable files never stop a scan. At most 20 per-file failures are listed; the audit record and session summary keep the total (`failureCount`, with `unlistedFailureCount` unlisted), and the footer says `audit failed (N failures)`. A scan reads files in path order, the order Git sorts paths in. Where Rerail walks the folders itself (a folder that is not a Git checkout, a checkout whose repository storage did not attach, and the folders a touched-files audit is given), a scan that stays within its budgets lists the same failures for the same files on every machine. In a Git checkout, failures to list a folder, read a `.gitignore` or read a name that is not UTF-8 still come in the order the filesystem lists folders, and the 100,000-file budget keeps the files the filesystem listed first.

Large files have no fixed cut-off:

- A file's shared work (parsing, tape, anchor index) and each clause's allowance scale with its size.
- A clause may visit `maxVisitedNodes` nodes or 16 per file node (`maxVisitsPerNode`), whichever is more.
- Each clause has its own allowance, so a costly rule fails alone.
- A file's clauses may together spend eight allowances per evaluation; a clause finding that spent fails without running.

A rule exhausting its own allowance in a full evaluation of the file is stored and reused by later scans. Failures that depend on what else ran (shared work, the ceiling, a partial evaluation) are re-evaluated next scan.

</details>

<details>
<summary>How gaps and blind files are reported</summary>

A coverage gap's failure suggests simplifying the rule or excluding generated or vendored files. One failure per such rule is kept past the list cap, and the footer counts them. A rule stopped by the file's work (code `file-budget-exceeded`) is also a gap, advised to exclude or split the file, but isn't counted.

A blind file is listed once as a failure marked `blind`, never cut, and reported in `blindFiles` and `blindFileCount`. Blind by work (`budget`) is a gap. Blind by syntax (`syntax`) is a partly read file: a repository audit lists it and completes; a touched-files scan fails.

A scan whose only failures are gaps completes, `rerail scan` exits `0`, and the footer counts unchecked files and the rules that ran out or were stopped, instead of "audit failed". Two cases are not gaps and fail the audit: more than `maxWitnesses` on a file (`witness-limit`), where the rule did read it, and a file past a rule's input limits (`input-limit`), which it never read.

</details>

#### Scan results

Scan requests and results are kept apart from ongoing settings and transcripts; a completed scan with no violations is a successful empty result.

<details>
<summary>Results, filters and host delivery</summary>

- Unreadable inputs and evaluator errors are execution failures, not violations.
- Queued or running requests aren't results; interrupted execution isn't success.
- Requests link to the audit IDs they produced; history keeps session, workspace, source revision and evaluated rule revisions.
- Historical records and work cancelled before evaluation have no compiled-rule provenance, so aren't attributed to today's rules. A recorded catalog with no individual revisions had no enabled code rules.

`repository_audits_list` indexes every repository in retained session history, and `repository_audit_entries_list` returns the latest repository audit's violations and failures as separate records. Filters run in the daemon with bounded pagination, so no caller loads a full result set. Filters are entry type (`kind=violation|failure`), rule mode (`mode=log|steer|block`), exact code, path substring and free text. Rule mode differs from an audit's run mode, filtered by `mode=steer|log` on `/api/audits`.

**Host capabilities.** Only the runtime owning a session executes its requests. OMP/Pi deliver in the background; Claude Code, Codex and Cursor get buffered guidance at their next supported hook event, so a finished scan doesn't prove delivery. Runtime failures stay diagnostics, never guidance. A closed or unavailable session can't be swapped for another.

</details>

## Operate

OMP and Pi manage conversation rules in-session with the `conversation_rules` tool and `/cosine-rules`, both in [internal testing](../README.md#internal-testing).

The tool supports `add`, `remove`, `list` and `test`. Rule changes and delivered-match state are session-scoped and replayable: OMP and Pi append native session entries; event-loop adapters append to the JSONL session ledger.

`/cosine-rules` supports:

```text
/cosine-rules list
/cosine-rules model
/cosine-rules reload
/cosine-rules test <rule-id> <text>
```

Use `test` to tune references and thresholds on positive and negative examples before enabling delivery.

## Semantic workspace

A lower-level programmatic interface to mark, select, embed and compare session content; it and its OMP and Pi tools are in [internal testing](../README.md#internal-testing).

- **`mark`** attaches application-defined metadata to stable content references.
- **`select`** resolves mark expressions plus source, owner, session and time filters.
- **`project`** renders and embeds items, groups, windows or a whole selection, with explicit budgets and lineage.
- **`relate`** compares projections by all-pairs, per-vector top-k or corresponding-group pairing, with optional reductions.

```ts
import {
  bundledModelPath,
  NativeSemanticEmbedder,
  OmpMessageContentSource,
  OmpWatermarkStore,
  SemanticWorkspace,
} from "@neralabs/rerail";

const entries = () => ctx.sessionManager.getBranch();
const semantics = new SemanticWorkspace({
  sources: [
    new OmpMessageContentSource({
      sessionId: ctx.sessionManager.getSessionId(),
      entries,
    }),
  ],
  watermarks: new OmpWatermarkStore({
    entries,
    appendEntry: (customType, data) => pi.appendEntry(customType, data),
  }),
  embedder: new NativeSemanticEmbedder(bundledModelPath()),
});

const recent = await semantics.select({
  from: { owners: ["user"] },
  order: "time-descending",
  limit: 1,
});

await semantics.mark({
  kind: "attach",
  targets: recent.items.map((item) => item.ref),
  watermarks: [
    {
      namespace: "handoff",
      key: "requirement",
      value: true,
      owner: "engineer",
      visibility: "private",
      createdAt: Date.now(),
    },
  ],
});
```

OMP and Pi expose these as native tools: `rerail_mark`, `rerail_select`, `rerail_project`, `rerail_relate`.

<details>
<summary>Mark semantics and adapter limits</summary>

These are building blocks, not a finished multiplayer coordination interface; marks stay local unless the caller supplies shared storage and synchronization.

- `ContentRef.span` addresses a UTF-16 text range within an item.
- Marks are exact-target: a mark on an item doesn't apply to its spans.
- Expired marks stay in the append-only ledger but drop out of selections.
- `visibility` is selection metadata, not access control.

Claude Code, Codex and Cursor lifecycle adapters aren't agent-visible tool surfaces; harness registrations call the event-loop interface directly.

</details>
