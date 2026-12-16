# Rule dimensions

A rule pack is one stack: a language (`python`), a framework (`django`, `react`) or a repository (`rerail`). A team's
code spans several stacks, and the questions it asks about its rules cut across them: which rules keep our data safe,
which guard against security holes, which ones are about speed. A rule's dimensions answer those questions. They are
given per rule in `pack.json` ([pack format](pack-format.md#packjson)) and read by the dashboard and the rule packs API.

```json
{
  "id": "django-practice-dispatch-in-atomic-request",
  "document": "rules/django-practice-dispatch-in-atomic-request.rerail",
  "title": "Django practice: a task enqueued or a mail sent from a view, or code it calls, while ATOMIC_REQUESTS wraps the request in a transaction",
  "group": "Django practice",
  "dimensions": { "risk": "data-safety", "layer": "jobs", "severity": "critical", "hazard": "tx.side-effect-before-commit" }
}
```

- [The dimensions](#the-dimensions)
- [Hazard ids](#hazard-ids)
- [Where they show](#where-they-show)
- [Side packs](#side-packs)

## The dimensions

`risk`, `layer` and `severity` are required together; `hazard` is optional. The values are fixed
(`RULE_RISKS` and `ruleDimensionsSchema` in `src/engine/catalog/rule-packs.ts`); a pack that uses another is refused.

**`risk`**: what goes wrong when the rule is broken. One per rule, the worst it guards against.

| Value | What goes wrong |
|---|---|
| `security` | Someone can read, change or run what they should not: injection, missing auth, secrets, exposed fields, XSS, SSRF, one user's data cached for another |
| `data-safety` | Stored data is lost, corrupted, duplicated or left inconsistent: transactions, bulk writes, lost updates, destructive migrations, work dispatched before commit |
| `availability` | The app goes down, blocks or fails to deploy: locking DDL, blocking calls in async code, connection or resource exhaustion, crashes at runtime, migrations that fail |
| `correctness` | A silently wrong result or broken behaviour, with no data lost: stale cache, wrong key, swallowed redirect, missing return |
| `performance` | Needless work or cost: N+1 queries, re-renders, clients built per request, unbounded reads |
| `maintainability` | Harder to change safely: deprecated APIs, code in the wrong layer or owner, duplication |
| `test-quality` | Tests that pass without checking what they claim, or that interfere with each other |

The risks follow the categories of change-requesting code review found across open-source projects: security and
privacy; data and persistence; concurrency, async and error handling; correctness; performance; architecture, reuse,
API design and naming; testing.

**`layer`**: where the code the rule reads lives.

| Value | Code |
|---|---|
| `ui` | Components, hooks, client state |
| `server` | Routes, views, handlers, server components and actions, middleware, dependencies |
| `data-access` | ORM queries, sessions, clients, transactions |
| `jobs` | Task queues and background work |
| `migrations` | Schema migrations and DDL |
| `tests` | Test code |
| `config` | Settings, environment, build, deploy, packaging |
| `code` | Language-level code, no framework |

**`severity`**: the worst realistic outcome of one violation that ships. `critical` (a breach, data loss or an
outage), `high` (a failure a user sees), `medium` (wrong or slow in some cases), `low` (friction).

## Hazard ids

A hazard id names one hazard whatever the stack: `<area>.<hazard>`, each part lowercase words joined by dashes. Rules
in different packs that catch the same thing share it, so the hazard can be followed across stacks: an index built
without `CONCURRENTLY` is the same hazard in a Prisma `migration.sql`, an Alembic `op.create_index` and a Django
`AddIndex`. Reuse an id before adding one.

| Area | Ids |
|---|---|
| `pg`: PostgreSQL migrations | `pg.index-blocks-writes`, `pg.concurrently-in-transaction`, `pg.not-null-without-default`, `pg.set-not-null-scans`, `pg.constraint-without-not-valid`, `pg.type-change-rewrites`, `pg.volatile-default-rewrites`, `pg.no-lock-timeout`, `pg.column-dropped-while-used`, `pg.rename-as-drop-add`, `pg.irreversible-migration` |
| `tx`: transactions | `tx.side-effect-before-commit` (a task, mail or HTTP call inside a transaction), `tx.outer-handle-in-transaction`, `tx.writes-without-transaction`, `tx.lock-outside-transaction`, `tx.read-modify-write` |
| `orm`: data access | `orm.query-in-loop`, `orm.bulk-write-skips-hooks`, `orm.unfiltered-bulk-write`, `orm.raw-sql-interpolation` |
| `async` | `async.blocking-call-in-async` |
| Web: `auth`, `input`, `data` | `auth.mutation-without-auth`, `input.mass-assignment`, `data.sensitive-fields-exposed` |

## Where they show

- **Dashboard.** A pack's page, a language's page and Search rules offer each risk their rules have in the Risk filter, with how many
  rules have it; several can be ticked at once. Each row shows the rule's risk as a label; what the risk means and
  the rule's severity, layer and hazard show on hover. A rule's details show the same label first under Source. Add rule packs shows which risks each pack's rules have, published packs too (`risks` on each pack of `GET /api/rule-packs/published`). The
  search box finds a rule by its risk
  (its name or its value: `data safety` or `data-safety`), severity, layer or hazard.
- **API.** `GET /api/rule-packs` (`rule_packs_list`) returns each rule's `dimensions` where its pack gives them.
- **Packs.** Every rule Rerail ships gives them. That covers Rerail's own rules (the `django`, `rerail`, `prisma`,
  `tanstack-query`, `postgres-migrations`, `alembic`, `celery`, `fastapi`, `pydantic`, `pytest` and `sqlalchemy`
  packs, and the practice and security rules of the `python`, `react` and `next` packs) and the ports in the
  `javascript`, `typescript`, `node`, `python`, `react`, `vue`, `next`, `php`, `blade`, `rust`, `sql` and `complexity`
  packs. A port's upstream categories (Clippy's groups, Ruff's prefixes, ESLint's rule types) are too coarse or
  disagree on what they sort by, so ports are tagged by hand.

## Side packs

Not built yet. This section is the design the dimensions lead to.

A side pack is a selection across the stack packs a repository has, by dimension: **Data safety**, **Security**,
**Zero-downtime Postgres** (`availability` in `migrations`). It holds no rules. It is a query over the dimensions
(`{ "select": { "risk": ["data-safety"] } }`, or `{ "risk": ["availability"], "layer": ["migrations"] }`) with a
starting `on` and `mode` for what it selects. Adding one to a folder turns on, in the mode it gives, every rule it
selects from the packs attached there; a rule a pack adds later joins it. Rules stay in their one pack.

What building it takes:

- A pack kind for it in `pack.json`: `select` in place of `rules`, and the start it gives.
- One more level in [precedence](rule-scoping.md#precedence): a rule's own setting, then a side pack's, then its pack's
  start. `repository_rules_get` names the side pack as what decided a field.
- Set-up offers side packs after the stack packs it matched, with the rules each would turn on in this repository.
- Enough tagged rules for each side pack to be worth adding. Today: Data safety has 5 Django rules, 2 Celery and 1
  each from FastAPI, Pydantic, SQLAlchemy and Prisma; Security 49 Python (47 of them Bandit's), 4 JavaScript, 4 React,
  3 Django (all DRF), 3 PHP, 2 Blade, 2 `rerail` and 1 each from Vue, Next.js, Celery, FastAPI, Pydantic and Prisma;
  Zero-downtime Postgres 4 Postgres migrations, 3 Alembic, 2 SQL (SQLFluff) and 1 Django.

## Tags

Dimensions sort a rule by what it guards against; tags name what it is about, the topics a person searches for across
packs and languages. A rule's `tags` are some of this fixed list, each once, so one topic is one tag in every pack and
every repository (`RULE_TAGS` in `src/engine/catalog/rule-schema.ts`). Each tag is one topic, broad enough to span packs.
A tag never repeats what a rule states elsewhere: its risk, its layer, its language or its pack. The one overlap is
`testing`, since most rules state no layer:

| Tag | A rule about |
|---|---|
| `accessibility` | markup that assistive technology can read |
| `architecture` | which module or layer owns what |
| `async` | `async` and `await`, promises, and blocking calls in async code |
| `authentication` | who a caller is: logins, sessions, tokens |
| `authorization` | what a caller may do: permissions and access checks |
| `caching` | caches, memoization and revalidation |
| `collections` | lists, maps and sets, iteration and comprehensions |
| `comparisons` | equality, identity, `typeof` and checks that are always true |
| `compatibility` | the language and runtime versions a project supports |
| `complexity` | size, nesting, branching and parameter count |
| `component-state` | props, local state and stores |
| `concurrency` | threads, locks, races and shared state |
| `control-flow` | branches, loops, returns and `finally` |
| `cryptography` | hashing, randomness, TLS and ciphers |
| `database-queries` | SQL and ORM queries: N+1, filters, loading |
| `datetime` | dates, times and time zones |
| `dead-code` | unused, unreachable or redundant code |
| `debug-code` | prints, `console` calls and `debugger` statements left in |
| `dependencies` | third-party packages and their versions |
| `deprecation` | deprecated or legacy APIs and syntax |
| `documentation` | docstrings, doc comments, comments and TODOs |
| `encapsulation` | what a module, class or struct exposes: public and private members |
| `error-handling` | raising, catching and propagating errors |
| `filesystem` | paths, files, directories and temporary files |
| `formatting` | whitespace, layout, quotes, braces and ordering |
| `http` | requests, responses, clients, CORS and timeouts |
| `idioms` | the simpler or idiomatic form of the same code |
| `imports` | import, require and export statements |
| `injection` | untrusted input reaching SQL, a shell, HTML or `eval` |
| `logging` | log calls, their levels and what they record |
| `mutability` | mutable defaults, mutated arguments and props, `const` |
| `naming` | names of identifiers and files |
| `null-handling` | `null`, `None`, `undefined` and optional values |
| `numbers` | numeric literals, parsing and precision |
| `processes` | subprocesses and shell commands |
| `rendering` | what a component renders and when it renders again |
| `resource-management` | files, connections and handles opened and closed |
| `scope` | where a name is declared and seen: shadowing, redeclaring, use before definition |
| `secrets` | credentials and keys in code, logs or settings |
| `serialization` | JSON, YAML, XML and pickle, and parsing them |
| `side-effects` | effects, and side effects in render or computed values |
| `strings` | building, formatting and encoding text, and regular expressions |
| `suppressions` | comments and attributes that silence a linter or type checker: `noqa`, `@ts-ignore`, `#[allow]` |
| `templates` | markup syntax: Blade, Vue templates, JSX |
| `testing` | assertions, fixtures, mocks and test structure |
| `transactions` | database transactions, commits, and the work done around them |
| `types` | type annotations, casts, `any` and type definitions |
| `validation` | checking input before it is used |

A pack gives them in `pack.json` ([pack format](pack-format.md#packjson)); a rule of a repository's own gives them in
its document, a `.tags "logging", "error-handling"` line in `.rerail` or `"tags"` in JSON. Rerail refuses a rule
naming a tag outside the list, with the list. `GET /api/rule-packs` returns each rule's tags, and the dashboard's
search finds a rule by them.
