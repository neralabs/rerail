# PostgreSQL migrations practice rules: cases Rerail wrote

The PostgreSQL migrations pack's own practice rules (`rules/postgres-migrations-practice-*.rerail`) and the ones left
out of it (`candidates/rules/postgres-migrations-practice-*.rerail`) port no linter, so this tool-pack has no upstream
tool, generator or `gates.yaml`. Its test data is one small repository per rule, under `authored/<name>/`, where
`<name>` is the rule id without its `postgres-migrations-practice-` prefix (`authored/lock-timeout/`), which keeps the
deepest case paths, and the publish request's, within the 200 characters a Windows checkout allows: a line ending in
`-- caught` must be reported and no other line may be. Each rule file's `.test cases exactly` block reads its
repository (`.fixture "<path>" from "../upstream/postgres-migrations-practice/authored/<name>/<path>"`,
`../../upstream/…` from `candidates/rules/`), so `rerail rules test rules/<rule>.rerail` runs it. Two directories are
shared, not one rule's: `authored/_git/`, the one-commit `.git` every case repository is given (each rule file's
`.fixtures repo` maps it to `.git/…`), and `authored/_other-databases/`, other databases' migrations every rule's tests
read and none may report. The cases are Rerail's (Apache-2.0, the pack's licence), written for these rules, so nothing
goes under `licenses/`. Everything under `authored/` is authored data by its path, so no file is listed here.

The cases are pack test data published to S3, not kept in git: run `npm run fixtures:pull -- --pack postgres-migrations`
to get them.
