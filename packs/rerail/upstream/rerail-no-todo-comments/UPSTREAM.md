# Rerail `rerail-no-todo-comments` rule: cases and golden evaluation corpus

The `rerail-no-todo-comments` rule in `packs/rerail/` (`rules/rerail-no-todo-comments.rerail` and
`rules/rerail-no-todo-comments.rust.rerail`) is Rerail's own repository rule rather than a port of an upstream linter,
so this directory has no upstream tool, generator, or `gates.yaml`.

Its test data archive (`test-data.lock`) holds the rule's case list (`rerail-no-todo-comments.cases.json`, run by
`test/cli/rerail-pack/`) and the golden and red-team evaluation corpus under `authored/` (`npm run fixtures:pull --
--pack rerail --tool rerail-no-todo-comments`). Everything here is Rerail's own work (Apache-2.0, the pack's licence),
so nothing goes under `licenses/`. Paths are relative to the pack directory.

| File | Origin |
| --- | --- |
| `upstream/rerail-no-todo-comments/rerail-no-todo-comments.cases.json` | written by Rerail |

| Under `authored/` | What it is |
| --- | --- |
| candidates.jsonl | The `rule-candidate/v1` intent-only candidate definition for `rerail-no-todo-comments` |
| golden/rerail-no-todo-comments/ | Frozen `golden.json` metadata plus `shown/` and `held/` sample files (real and TypeScript-verified synthetic violating and near-miss variants) |
| attacks/rerail-no-todo-comments/ | Red-team misfire and evade fixture files generated while evaluating the rule |
