# Writing path and text rules

A code rule doesn't have to parse code. A `.rerail` rule can read any text file, in any language or none, as lines of
text, and every file's path:

| You want to say | The rule reads | Reported at |
|---|---|---|
| "this text should not appear in these files" | each line, `document_line(d, l)`, with a regex: `line_regex_match("…", l, m)` | the match: `path:line:column` |
| "a file with this kind of path should not exist" | the file's path or name, `doc(d, path, _)` or `file_name(d, name)`, with `match("…", name)` | the file's first line |
| "the files this rule's scope names should not exist" | each file in scope, `document_line_by_number(d, 1, l)` | the file's first line |

For syntax, see [Writing a code rule](../skills/rerail-create/references/code-rules.md). Core's library,
[`core.rerail`](rule-syntax/lib/core.rerail), declares every relation a rule can read.

## Which files these rules read

A rule reads the files its `.scope text` globs name as text, with no syntax tree, and the files of its `.language`, if
it has one, parsed. `.scope include` and `.scope exclude` narrow both. A file whose name starts with `.`, such as
`.gitattributes`, is never read as text.

<details>
<summary>Files no rule reads</summary>

- **Binary files**, with a NUL byte. `rerail rules test` counts those in a rule's scope, so you can see what it passed
  over.
- **Skipped folders**: `.git`, `node_modules`, `dist`, `build`, `target`, `vendor`, `coverage` and the rest in the
  [reference](reference.md#folders-rerail-never-reads) at any depth, even when Git does not ignore them.
- **Files Git ignores**, while the repository follows `.gitignore`.
- **Files named like secrets**: `.env`, `.npmrc`, `secrets.yaml`, `id_rsa`, `*.pem`, `*.key`, `*.tfstate`, anything
  under `.ssh/` or `.aws/`, and the rest of `SENSITIVE_FILE_NAMES` and `SENSITIVE_FOLDER_NAMES` in
  `src/engine/path-boundary.ts`. A rule's run reads none of them, so no rule sees their text or path.

</details>

A file too large to read is reported as not checked, not passed over. A large `yarn.lock` or `.csv` under a `**/*` rule
is the usual case; exclude it if the rule is not about it. The limit is 32 MB in an audit and 1 MB in a session, which
reads files as the agent edits them. In a session, a file over the limit that a shell command, Git or a new worktree
brings, such as a committed generated `openapi.json`, fails no audit: the turn end lists it once as a place the rules
could not check, and the other files are checked. A file the agent writes over the limit with its edit tool fails that
edit's audit.

## Text in files

`line_regex_match("…", l, m)` gives each match `m` of the regex in line `l`, and the rule reports it at its line and
column.

This one catches an old folder name anywhere it is still written, `Justfile` and lock files included:

```rerail draft
.policy "local:no-old-tools-path" revision 1
.engine "0.3.0"
.description "Refer to scripts/ instead of the old tools/ folder, which was renamed."
.mode steer
.scope include "**/*"
.scope text "**/*"
.scope exclude "CHANGELOG.md"

.violation OldToolsPath(at: match) "The tools/ folder is now scripts/: update this reference."
OldToolsPath(m) :- document_line(_, l), line_regex_match("\\btools/", l, m).

.test caught exactly
    .fixture "Justfile" ```
        lint:
            node tools/lint.mjs
        ```
    .fixture "src/build.ts" ```
        import { run } from '../tools/run';
        ```
    .expect OldToolsPath at "Justfile":2
    .expect OldToolsPath at "src/build.ts":1
.end

.test passes exactly
    .fixture "Justfile" ```
        lint:
            node scripts/lint.mjs
            node devtools/check.mjs
        ```
    .fixture "CHANGELOG.md" ```
        - tools/ is now scripts/
        ```
.end
```

The dialect has no look-around and no backreferences, and `\b` is ASCII. In a `.rerail` string, write every backslash
twice. Put exceptions a pattern cannot express in `.scope exclude`.

## Where files live

`doc(d, path, _)` gives each file's repository-relative path, with `/` between folders, and `file_name(d, name)` its
name. `match` tests the whole string, and a named group (`(?<NAME>…)`) binds a variable the message can name.

A rule about a path reports the file at its first line, once per file however often the pattern matches.

```rerail draft
.policy "local:kebab-case-components" revision 1
.engine "0.3.0"
.description "Name component files in kebab-case."
.mode steer
.scope include "src/components/**/*.tsx"
.scope text "src/components/**/*.tsx"

.violation ComponentFileCase(at: line, name: symbol) "Rename {name}.tsx to kebab-case, for example user-card.tsx."
ComponentFileCase(l, NAME) :- file_name(d, f), match("(?<NAME>.*[A-Z_].*)\\.tsx", f), document_line_by_number(d, 1, l).

.test caught exactly
    .fixture "src/components/UserCard.tsx" ```
        export {};
        ```
    .fixture "src/components/admin/order_table.tsx" ```
        export {};
        ```
    .expect ComponentFileCase at "src/components/UserCard.tsx":1
    .expect ComponentFileCase at "src/components/admin/order_table.tsx":1
.end

.test passes exactly
    .fixture "src/components/user-card.tsx" ```
        export {};
        ```
    .fixture "src/components/Admin/user-table.tsx" ```
        export {};
        ```
.end
```

## Files that should not exist

A rule that reports every file in scope lets the scope name the unwanted files and `.scope exclude` the exceptions.

```rerail draft
.policy "local:pack-json-placement" revision 1
.engine "0.3.0"
.description "Keep each pack's pack.json at the top of its pack folder."
.mode steer
.scope include "**/pack.json"
.scope text "**/pack.json"
.scope exclude "packs/*/pack.json"

.violation MisplacedPackJson(at: line) "Move this pack.json to the top of its pack folder, packs/<name>/pack.json."
MisplacedPackJson(l) :- document_line_by_number(_, 1, l).

.test caught exactly
    .fixture "packs/python/rules/pack.json" ```
        {}
        ```
    .expect MisplacedPackJson at "packs/python/rules/pack.json":1
.end

.test passes exactly
    .fixture "packs/python/pack.json" ```
        {}
        ```
    .fixture "packs/python/rules/rule.json" ```
        {}
        ```
.end
```

To silence one file, exclude it from the rule's scope. A rule that reads only paths reads no text, so a test
fixture's content can be anything.

## Test it

Each example above is a complete rule: the rule plus the tests it must pass.

Save one to a `.rerail` file outside the repository and run:

```sh
rerail rules test <name>.rerail          # run its .test blocks, list the matches in this repository
rerail rules test <name>.rerail --json   # the same, with every match
```

Then save it in the repository's `.rerail/rules/` folder, where new rules live.

The text report shows the first five matches; `--json` lists every one, for comparing with another tool's results.

<details>
<summary>Files the repository pass skips</summary>

The repository pass of `rules test` shows the coding agent lines of your files. So it skips hidden files (such as
`.gitattributes`, `.editorconfig`), secret-named files and Git-ignored files, and counts them without names
([Reference](reference.md#scan-and-settings-controls)).

</details>
