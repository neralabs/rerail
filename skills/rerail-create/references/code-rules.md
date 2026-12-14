# Writing a code rule

A code rule is a `.rerail` file: a few settings, then rules in Datalog over the repository's files and their syntax trees.
After the agent writes files, once the checkout has had no write for 10 seconds or the agent's turn ends, Rerail runs the
rule over every file in its scope, so a rule can compare one file with another. The file carries its own tests:
`rerail rules test <rule>.rerail --json` runs them and then the rule over the repository, and `rerail rules add` runs them
again before it stores the rule.

Every `rerail draft` block on this page is a complete rule, and Rerail's test suite runs each one's tests. Write JSON only
for what a `.rerail` rule cannot do yet: [When to write JSON](#when-to-write-json).

## Anatomy

```rerail
.policy "local:<short-kebab-name>" revision 1
.engine "0.3.0"
.description "One imperative sentence: what the rule wants; a short reason if it isn't obvious."
.language typescript
.mode steer
.scope include "src/**/*.ts", "src/**/*.tsx"
.scope exclude "**/*.test.*"

.violation ConsoleLog(at: node) "What to change in this code, and when to leave it."
ConsoleLog(c) :- c ~ `console.log($$$ARGS)`.

.test caught exactly
    .fixture "src/a.ts" ```
        console.log('x');
        ```
    .expect ConsoleLog at "src/a.ts":1
.end
```

- **`.policy`** names the rule's id, `local:<short-kebab-name>`, and its revision. **Raise the revision** every time you
  change a rule that has been added.
- **`.engine "0.3.0"`** is the Rerail version the rule is written for. Rerail refuses a rule that declares a newer one
  than it runs, and runs one that declares an older one with a warning. Write the rule in 0.3.0's language: see
  [Rules written before 0.3.0](#rules-written-before-030).
- **`.description`** is how the dashboard lists the rule: a `.rerail` rule has no separate title, and `rules add` refuses
  one without a description. See [Writing the description](#writing-the-description).
- **`.language`** is the grammar its files are parsed with: one of the values under [Languages](#languages).
- **`.mode`** is `steer` or `log`. Never `block`: `rules add` refuses it.
- **`.scope include`** and **`.scope exclude`** hold repository-relative globs. Excludes win. Name the folders the rule is
  about, and exclude tests, generated code, fixtures and vendored code unless the rule is about them. A file outside the
  scope is not read at all, so a fixture outside it shows the scope works.
- **`.violation`** declares what the rule reports, and its message: see [Writing the message](#writing-the-message). The
  rules below it say when: `ConsoleLog(c) :- …` reports node `c` wherever the body after `:-` holds. Its line is the
  finding's line.
- **`.test`** blocks are the rule's cases; `rules test --json` reports them in `tests`. See [Tests](#tests).
- **`#include "<language>/<file>.rerail"`** brings in a library of core's, such as `python/ast.rerail`. Core's library ships
  with Rerail: see [More](#more).

A `.rerail` rule is added to the whole repository, or where it is added already; it has no `folder` of its own.

## Tests

A `.test` block is one run of the rule over the files it names, read together as one small repository:

- **`.fixture "<path>"`** followed by the file's text in a fenced block, indented. Write every fixture inline: a fixture
  read from another file (`from "<file>"`) is found when you test and add the rule, and not when it is shown and added
  again later.
- **`.expect <Violation> at "<path>":<line>`**: the rule reports there. Lines count from the fixture's first line, as
  the file reads once its indent is removed.
- **`.expect no <Violation>`**: the rule reports nothing in this test.
- **`exactly`** after the test's name: anything reported that no `.expect` names fails the test. Use it on every test, so a
  test of what the rule catches also shows what it lets through.

You need at least two places the rule must report and at least two it must let through, one of them a near miss: code that
looks like a violation but is not. A file that does not parse has no syntax tree for the rule (its path is still there),
so a pattern finds nothing in a broken fixture and it reads as let through: check that a passing test's fixtures parse.

Because a test's fixtures are read together, a test proves a rule over more than one file: put the files that pair up and
the file that lacks its pair in one test, as [the module without its test](#a-module-without-its-test-across-files) does.

## Matching

| To match | Write | Notes |
|---|---|---|
| A call, an expression or a statement | `` c ~ `console.log($$$ARGS)` `` | A code pattern in the rule's language. `$X` matches one node and binds the variable `X`; `$$$X` matches any number. Ignores strings and comments |
| A node by its grammar kind and parts | `kind(n, "import_statement"), field(n, "source", s)` | Kinds and field names are the grammar's own (tree-sitter's) |
| A name, a literal or a path | `name(a, n), glob("router.{get,post}", n)` | `text` is a name's or a literal's text, `name` an identifier or a dotted name. `glob`, `prefix`, `contains` and `match` (a regex) test them |
| A larger node's source | `node_text(d, t), prefix("@router.", t)` | Test it with `prefix` or `contains`: `match`, and `glob` with a wildcard, find nothing in it |
| Code only in some context | `nearest(c, f, fdef), op(f, "async")` | `nearest(n, a, set)`: `a` is the closest ancestor of `n` whose kind is in `set`. `inside` and `has` look anywhere above or below |
| A file by its path | `doc(d, path, _)`, `docof(n, d)` | `doc` is one row per file in scope; `docof` gives the file a node is in |
| A line of any text file | `.scope text "Justfile"`, `document_line(d, l), line_text(l, t)` | For files with no grammar; test the line with `glob` or `prefix`: `match` finds nothing in it |
| Across files | joins on `doc`, `!` and `count` | See [Rules across files](#rules-across-files) |

A set of kinds, which `nearest`, `inside` and `has` take, is a relation you declare: `.decl fdef(k: symbol)` and the fact
`fdef("function_definition").`

- **A message that names what matched** declares it as a column: `.violation NoTest(at: node, name: symbol) "Add
  test/cli/{name}-cli.test.ts."`, reported as `NoTest(r, name) :- …`.
- **Regexes** in `match` have no look-around and no backreferences, and `\b` is ASCII. In a `.rerail` string, write every
  backslash twice: `"\\.ts$"`. A named group binds a variable: `match("^src/(?<N>[^/]+)\\.ts$", p)` binds `N`.
- **Test what holds the text you mean.** A rule that never reports, with tests that expect it to, often tests text the
  relation does not hold: the decorator `@router.post("/runs")` has no `text`, its `node_text` does, and its dotted name
  `router.post` is the `name` of the attribute inside it. Find the smallest node whose `text` or `name` is what you test.
- **A call in C or C++:** a pattern parses as a whole file, where a bare `gets($A)` reads as a declaration. Match the kind
  instead: `kind(c, "call_expression"), field(c, "function", f), text(f, "gets")`.

When `rules test` answers that a relation is "not lowered yet" or has no rows for the rule's language, write the rule with
another relation, or as JSON.

## Languages

A code pattern matches a call, an expression or a statement in Python, JavaScript, TypeScript, PHP, Blade, Rust, SQL, Vue, Java, Kotlin, Scala, Swift, C, C++, C# or Go, or a node of an HTML, CSS, Markdown or JSON file.

Rerail parses Python, JavaScript (`.js`, `.jsx`, `.mjs`, `.cjs`), TypeScript (`.ts`, `.tsx`), PHP, Blade, Rust, SQL, Vue,
Java, Kotlin (`.kt`, `.kts`), Scala (`.scala`, `.sc`), Swift (`.swift`), C (`.c`), C++ (`.cpp`, `.cc`, `.h` and the like),
C# (`.cs`), Go, HTML (`.html`, `.htm`), CSS, Markdown (`.md`, `.markdown`) and JSON. For Java, Kotlin, Scala, Swift, C,
C++, C#, Go, HTML, CSS, Markdown and JSON it reads syntax only: a JSON rule for them leaves `resolves`, `binds`, `value`,
`compare`, `arguments`, `calls` and `formatArgs` out, and `rerail rules test` refuses such a draft
(`language-not-supported`, or an invalid rule for JSON).

A `.rerail` rule's `.language` (and a JSON `ast` query's `language`) is set to `python`, `javascript`, `typescript`,
`php`, `blade`, `rust`, `sql`, `vue`, `java`, `kotlin`, `scala`, `swift`, `c`, `cpp`, `csharp`, `go`, `html`, `css`,
`markdown` or `json`.

## Rules across files

A rule reads every file in its scope at once, so it can require something of one file that another file supplies. A
relation without a qualifier runs per file; declare any relation that gathers facts across files `cross_file staged`
(holding symbols or `doc` keys, never `node` ids, with a `doc` column when each row comes from one file, read at `_`):

- **A pairing** ("every module has its test"): derive what each side holds, keyed by a shared name, and report the side
  whose pair is missing with `!`.
- **A count** ("one module creates the client"): count with `n = count : { r(_) }`, and report past the limit.
- **A dependency** ("shared imports nothing above it") is a rule over one file's imports; it needs no other file.

Put the finding on the file whose edit breaks the rule, on a line that edit writes: the agent is steered by findings in
what it wrote. A new module without its test is reported on its first line, which the agent wrote.

The scope must hold both sides: a pairing rule's scope names the modules and their tests. Its test must too: one test with
both a module that has its pair and one that lacks it. That test proves the pairing works; the repo pass then shows where
the repository lacks it.

## Writing the description

The description is how people find the rule in the dashboard: it lists the rule by it, and leads the rule's panel with it.
The agent never reads it.

1. **The person's own words** when they gave the rule: what they wrote or said, cut down to the rule itself, kept as a
   statement if they wrote one ("Every module in src/cli has its own test"). Never turn it into advice for one edit.
2. **Without their words** (a rule from evidence, a standards file or the code), the sentence a developer here would write
   in a list of house rules.
3. Readable at a glance, in plain English. No code or source material: no snippets, regexes, node kinds, globs or backticks.
   Naming the API, file or folder the rule is about is fine ("console.log", "src/db").
4. Without their words, one sentence that starts with a verb (Avoid, Use, Prefer, Keep, Add, Don't…). Either way it ends
   with a period, optionally followed by `; <short reason>`. A reason only when it isn't obvious.
5. At most 200 characters; under about 80 reads best in a list.
6. Accurate: it matches what the rule and its scope catch, no more and no less. No origin: no linter or rule names, no
   versions, no rule id.
7. Name the language or file type when a sibling rule covers another one, and keep thresholds that matter ("more than 5
   parameters").

What it deliberately lets through can go after the semicolon when it fits and matters to a reader: `Log through logger in
application code, not console.log; scripts and tests may print.`

**A JSON rule's `title`** (a command rule's, or a code rule kept in JSON) is how the dashboard lists it, and `rules add`
refuses a rule without one. Write it by rules 1 to 3 and 6 above, under about 80 characters (at most 200), with no
trailing period: `Don't skip the git hooks`.

## Writing the message

The message is what the agent acts on. Rerail shows it as one line in a block that already gives the location, the rule
id and "fix it, or tell the user why you won't":

```
Rerail found 1 problem in your last edit:
- src/api/orders.ts:2:3 — <message> [local:use-the-logger]
Fix it, or tell the user in one line why you won't and run `rerail feedback local:use-the-logger '<that line>'`.
```

So the message tells the agent what to change and, when the change could be wrong, when not to.

1. **Name the change:** a replacement or what to remove. A fact or a ban alone isn't advice. Where a helper exists,
   point to it rather than saying "remove" or "delete": a steer to delete is the most common harmful steer.
2. **Say when to leave it alone** if following it would be wrong for some code it matches, or what the change trades
   off.
3. **State a risk only as far as the rule can confirm it,** without softening ("consider") or shouting (NEVER, MUST).
4. **Be right for every match you don't exempt,** and name what matched (a `{column}`) where that shows which code you
   mean.
5. **Leave out the rule id, location, "Rerail" and "fix it or explain",** and name no linter, rule code, tool version
   or matcher term outside quoted code.
6. **At most 200 characters for each text it can show**, in any number of sentences.
7. **Give matches that need different advice different violations** (`x == None` and `x != None`).

| Instead of | Write |
|---|---|
| `Bandit B113 (request-without-timeout)` | `Pass a finite timeout to this HTTP call; without one a slow server can hang the program.` |
| `zip() without an explicit strict= parameter` | ``Pass `strict=` explicitly: `strict=True` when lengths must match, `strict=False` when truncation is intended.`` |
| `` Comparison to `None` should be `cond is None` ``, one violation for `==` and `!=` | One each: ``Use `is None` instead of `== None` for this comparison.`` and ``Use `is not None` instead of `!= None` for this comparison.`` |

Also:

- **Do not word it around one literal variant.** Write "with or without `override`", not "`override get`".
- **Do not claim what the rule did not check.** Write "this rule found no write to `{name}` in the loop", not "`{name}`
  never changes".

## Examples

### An import boundary

UI components must not reach into the database layer.

```rerail draft
.policy "local:no-db-imports-in-components" revision 1
.engine "0.3.0"
.description "Read data in components under src/components through the hooks in src/data, not by importing src/db; type-only imports are fine."
.language typescript
.mode steer
.scope include "src/components/**/*.ts", "src/components/**/*.tsx"
.scope exclude "**/*.test.*"

.violation DbImport(at: node) "Read this data through a hook in src/data instead of importing src/db, adding a hook if none fits."
DbImport(n) :- kind(n, "import_statement"), field(n, "source", s), text(s, t),
    match("^['\"](@/db|(\\.\\./)+db)(/[^'\"]*)?['\"]$", t), !op(n, "type").

.test caught exactly
    .fixture "src/components/UserCard.tsx" ```
        import { getUser } from '@/db/users';
        export function UserCard() { return null; }
        ```
    .fixture "src/components/admin/Table.tsx" ```
        import db, { tx } from '../../db';
        ```
    .fixture "src/components/Orders.tsx" ```
        import * as orders from '@/db/orders';
        ```
    .expect DbImport at "src/components/UserCard.tsx":1
    .expect DbImport at "src/components/admin/Table.tsx":1
    .expect DbImport at "src/components/Orders.tsx":1
.end

.test passes exactly
    .fixture "src/components/UserCard.tsx" ```
        import { useUser } from '@/data/users';
        import type { User } from '@/db/users';
        import { dbg } from '@/dbg';
        ```
    .fixture "src/data/users.ts" ```
        import { getUser } from '@/db/users';
        ```
.end
```

Adapt the paths to the repo: this one has a `@/db` alias and relative imports. `!op(n, "type")` lets `import type` through,
and `@/dbg` is the near miss the regex's end has to stop. It does not cover the inline form `import { type User }`,
`export … from` or `import()`; extend it if the repo writes those. The file in `src/data` passes because it is outside the
scope.

### A repo convention

The repo logs through its logger; agents reach for `console.log`.

```rerail draft
.policy "local:use-the-logger" revision 1
.engine "0.3.0"
.description "Log through logger in application code, not console.log; scripts and tests may print."
.language typescript
.mode steer
.scope include "src/**/*.ts", "src/**/*.tsx"
.scope exclude "**/*.test.*", "src/scripts/**"

.violation ConsoleLog(at: node) "Log through `logger` from src/log.ts (`logger.info`, `logger.debug`) instead of console.log."
ConsoleLog(c) :- c ~ `console.log($$$ARGS)`.

.test caught exactly
    .fixture "src/api/orders.ts" ```
        export function place() {
          console.log('placing');
        }
        ```
    .fixture "src/ui/Cart.tsx" ```
        export const Cart = () => { console.log({ items: 1 }); return null; };
        ```
    .expect ConsoleLog at "src/api/orders.ts":2
    .expect ConsoleLog at "src/ui/Cart.tsx":1
.end

.test passes exactly
    .fixture "src/api/orders.ts" ```
        import { logger } from '../log';
        export function place() {
          logger.info('placing');
        }
        ```
    .fixture "src/api/help.ts" ```
        const help = 'call console.log(x) to debug';
        ```
    .fixture "src/scripts/seed.ts" ```
        console.log('seeded');
        ```
.end
```

The string mentioning `console.log(x)` passes. A regex over the file's text would have caught it.

### A defect only in context

`time.sleep` is fine in sync code and a bug in `async def`.

```rerail draft
.policy "local:no-blocking-sleep-in-async" revision 1
.engine "0.3.0"
.description "Use await asyncio.sleep instead of time.sleep inside async functions; time.sleep blocks the event loop."
.language python
.mode steer
.scope include "**/*.py"
.scope exclude "**/.venv/**"

// The function a call runs in: a def, or a lambda, whose body is never async.
.decl fdef(k: symbol)
fdef("function_definition").
fdef("lambda").

.violation BlockingSleep(at: node) "Replace time.sleep with `await asyncio.sleep(...)`; it blocks the event loop inside async code."
BlockingSleep(c) :- c ~ `time.sleep($$$ARGS)`, nearest(c, f, fdef), op(f, "async").

.test caught exactly
    .fixture "app/jobs.py" ```
        import time

        async def poll():
            time.sleep(1)

        class W:
            async def run(self):
                if True:
                    time.sleep(0.5)
        ```
    .expect BlockingSleep at "app/jobs.py":4
    .expect BlockingSleep at "app/jobs.py":9
.end

.test passes exactly
    .fixture "app/jobs.py" ```
        import asyncio
        import time

        async def poll():
            await asyncio.sleep(1)

        def sync_poll():
            time.sleep(1)

        async def outer():
            def worker():
                time.sleep(1)
            return worker

        async def offload(loop):
            await loop.run_in_executor(None, lambda: time.sleep(1))
        ```
.end
```

`nearest` finds the call's own function, so the last two functions are the near misses: a sync worker defined inside an
async function may sleep, and so may a lambda handed to a thread, where `await` cannot go. It does not see `sleep`
imported another way (`from time import sleep`): where the repo writes that, extend the rule to it, with a test.

### A module without its test, across files

Every command module in `src/cli` has a test named after it in `test/cli`.

```rerail draft
.policy "local:cli-module-has-test" revision 1
.engine "0.3.0"
.description "Give every command module in src/cli its own test file in test/cli, named after it."
.language typescript
.mode steer
.scope include "src/cli/*-cli.ts", "test/cli/*-cli.test.ts"

.decl module(d: doc, name: symbol)
module(d, N) :- doc(d, p, _), match("^src/cli/(?<N>[^/]+)-cli\\.ts$", p).
.decl tested(d: doc, name: symbol) cross_file staged
tested(d, N) :- doc(d, p, _), match("^test/cli/(?<N>[^/]+)-cli\\.test\\.ts$", p).

.violation NoTest(at: node, name: symbol) "Add test/cli/{name}-cli.test.ts for this module, covering the commands it adds."
NoTest(r, name) :- module(d, name), !tested(_, name), kind(r, "program"), docof(r, d).

.test one_module_lacks_its_test exactly
    .fixture "src/cli/alpha-cli.ts" ```
        export const alpha = 1;
        ```
    .fixture "src/cli/beta-cli.ts" ```
        export const beta = 1;
        ```
    .fixture "test/cli/beta-cli.test.ts" ```
        import { beta } from '../../src/cli/beta-cli';
        ```
    .fixture "test/cli/gamma-cli.test.ts" ```
        export {};
        ```
    .expect NoTest at "src/cli/alpha-cli.ts":1
.end

.test every_module_has_its_test exactly
    .fixture "src/cli/alpha-cli.ts" ```
        export const alpha = 1;
        ```
    .fixture "test/cli/alpha-cli.test.ts" ```
        import { alpha } from '../../src/cli/alpha-cli';
        ```
.end
```

The finding is on the module's first line (`kind(r, "program")` is the whole file). `beta` passes in the same test as
`alpha` fails, which is what proves the pairing. `gamma-cli.test.ts` is the near miss: a test with no module, which the
rule must not report.

### One per repository, across files

The repo creates its database client in one module and imports it everywhere else.

```rerail draft
.policy "local:one-database-client" revision 1
.engine "0.3.0"
.description "Create the Prisma client in one module only, and import it from there everywhere else."
.language typescript
.mode steer
.scope include "src/**/*.ts"
.scope exclude "**/*.test.ts"

.decl creates(d: doc, c: node)
creates(d, c) :- c ~ `new PrismaClient($$$ARGS)`, docof(c, d).
.decl creator(d: doc)
creator(d) :- creates(d, _).
.decl creators(n: number) cross_file staged
creators(n) :- n = count : { creator(_) }.

.violation SecondClient(at: node) "Create the Prisma client in one module and import it here; each new PrismaClient opens its own connection pool."
SecondClient(c) :- creates(_, c), creators(n), n > 1.

.test two_modules_create_one exactly
    .fixture "src/db/client.ts" ```
        import { PrismaClient } from '@prisma/client';
        export const db = new PrismaClient();
        ```
    .fixture "src/jobs/sync.ts" ```
        import { PrismaClient } from '@prisma/client';
        const db = new PrismaClient({ log: ['query'] });
        ```
    .expect SecondClient at "src/db/client.ts":2
    .expect SecondClient at "src/jobs/sync.ts":2
.end

.test one_module_creates_it exactly
    .fixture "src/db/client.ts" ```
        import { PrismaClient } from '@prisma/client';
        export const db = new PrismaClient();
        ```
    .fixture "src/jobs/sync.ts" ```
        import { db } from '../db/client';
        ```
    .fixture "src/db/client.test.ts" ```
        import { PrismaClient } from '@prisma/client';
        const test = new PrismaClient();
        ```
.end
```

With no module named as the one home, the rule reports every one that creates a client once two do. Where the repo has a
home, name it instead and report creation anywhere else: that needs no count.

## When to write JSON

A `.rerail` rule cannot yet carry a `fix`, run in Block, read the agent's tool calls (a command rule:
[conversation-rules.md](conversation-rules.md)) or take options; `rules add` refuses each. It also cannot use a relation
`rules test` says is not lowered yet for its language, or check files of two languages in one rule: its one `.language`
parses only that language's files (`vue` no `.ts` file, `php` no `.blade.php` template). For those, write a
`rerail.policy/v1` JSON draft, and say in the read-back why the rule is JSON. `rerail rules test --help` prints the
draft format, with an example. In a JSON draft:

- **`scope.exclude` is required**, even when empty: `"exclude": []`.
- **Clause kinds.** `forbid` reports a match in one file. `require_each` reports each subject row that has no matching
  evidence row, and `budget` reports each group whose rows count past its limit: both read other files. `relational`,
  `llm` and `define` are for Rerail's own packs.
- **`inside` and `has`** look only at the parent or direct children unless they set `stopBy`: `"end"` (anywhere), or a
  rule the search stops at (`"stopBy": { "kind": "function_definition" }`). As in ast-grep, `field` limits them to one
  field of the node (`"field": "body"`).
- **Cases are single files**, each run alone. A `require_each` or `budget` clause cannot be proved by its cases: the repo
  pass is its proof, so read every match in `repository.matches`, and put both sides' counts in the Tested row.
- **The repo pass** reports in `--json`: every match in `repository.matches`, and in `repository.unchecked.files` the files
  the rule could not finish checking within its work budget. Those files have no matches whatever they hold.

## Rules written before 0.3.0

Rerail 0.3.0 changed the rule language, and refuses a rule that still uses what it removed. Never copy those constructs
from an older rule. To bring one up to 0.3.0 (a rule in `.rerail/rules/` that `rules test` refuses or `rerail packs
list` leaves out), raise its revision and:

- Add `.engine "0.3.0"` below `.policy`.
- Type every column: a file is `doc`, never `number`; a place is `node`, `line`, `token`, `match` or `place`, never `loc`
  or `span`.
- Declare a relation that gathers facts across files `cross_file`, and `staged` too when a per-file rule reads it, as
  [Rules across files](#rules-across-files) says.
- Replace `guest`, `doc_role` and `doc_root` with `parsed`, `guest_of`, `guest_place` and `doc_grammar`, and drop
  `.guests` (`.embedded on` reads the programs other languages' files hold).
- Replace `src_line_lf`, `tape_line`, `split_line` and `lf_line` with `document_line` (or `document_line_by_number`) and
  `line_text`, and the untyped place reads with their typed forms: `line` with `node_line_number`, `col` with
  `node_start_column`, `source` with `document_source`, `first_token` with `node_to_first_token`.

[Writing rules](https://github.com/neralabs/rerail/blob/main/docs/writing-rules.md#engine-version-header-and-migrating-02x-rerail-rules-to-030)
lists every change. Where the `rerail` pack is installed (`rerail packs list` lists it; `rerail packs add rerail` adds
it), its `rr-*` rules check the repository's `.rerail` files and name each removed construct with its replacement.

## More

Core's library is in the Rerail package, under `docs/rule-syntax/lib/`: `core.rerail` declares every relation a rule can
read, each with an example, and the folders beside it hold each language's library (`python/ast.rerail`,
`tsx/jsx.rerail`). The package is the folder above `dist/cli/cli.js` in the command your launcher runs: for Rerail's
managed install, `~/.rerail/current`. `rerail rules show <id>` prints any rule Rerail ships; every pack's rules are
written in `.rerail`, with the files they include beside them (the Django pack's `#include "lib/django.rerail"`).
