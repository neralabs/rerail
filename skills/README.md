# Skills

Instructions a coding agent follows for a Rerail command. They ship in the package (`files` in `package.json`).
Each command file points the agent here, with the installed package's path.

| Skill | Command | What it does |
|---|---|---|
| [rerail-create](rerail-create/SKILL.md) | `/rerail-create` (`$rerail-create` in Codex) | Suggests rules from the repo's sessions and standards, and adds the ones that pass their tests, each in the mode its draft sets. Writes, tests and tunes a rule the person asks for, and adds it only after they say yes: in the repo as a file in its `.rerail/rules/`, or on this computer for the repo when they ask. |
| [rerail-bug-report](rerail-bug-report/SKILL.md) | `/rerail-bug-report` (`$rerail-bug-report` in Codex) | Works out whether a problem is an engine bug, a bug in a rule that ships with Rerail, or a bug in the person's own rule. Helps fix their own rule, and offers to report the other two in an issue |

A skill is Markdown for the agent: `SKILL.md`, plus `references/` that it reads when a step names one, and `examples/` (for
`rerail-create`, [a rule an OMP session made for this repository](rerail-create/examples/no-hand-edits-to-generated-files.md),
with the replay that proves it). It holds no rule
documents (`docs/repository-structure.md`, metrics 2 and 3). Every rule draft in a skill is a fenced `rerail draft` block (a `.rerail` rule) or `json draft` block (a JSON rule), and
`test/cli/rule-writing-skill.test.ts` runs each one through the engine.
