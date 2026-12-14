# Release prep

Release prep checks the open Release pull request's changelogs, README and docs against the pull requests merged
since the stable release, and keeps one commit of edits on top of the Release commit. [docs/release.md](../docs/release.md),
"Release pull request", describes it.

It runs on neralabs/reviewer's task workflow (`.github/workflows/release-prep.yml`), which reads this file from `main`
only: the block below says which branch a run may write, which paths and `package.json` keys it may change, which
folders the model may write, and which scripts the plan, model and export steps run. A change to this file changes
what release prep may do, so review it like code.

```json reviewer-task
{
  "skill": "release-prep",
  "target": { "branch": "changeset-release/main", "baseAuthor": "neralabs-ci[bot]" },
  "editablePaths": [
    "CHANGELOG.md",
    "packs/*/CHANGELOG.md",
    "README.md",
    "packs/*/README.md",
    "context7.json",
    "docs/**/*.md",
    "!docs/rule-syntax/lib/**",
    "skills/**/*.md",
    "plugins/*/skills/**/*.md",
    "**/package.json"
  ],
  "packageJsonKeys": {
    "keywords": { "type": "string-list", "maxItems": 20, "itemLength": [1, 50] },
    "repository": { "type": "repository", "repo": "neralabs/rerail" }
  },
  "writable": {
    "files": ["baseline.md", "status.md"],
    "folders": ["findings", "edits", "undo", "stale"],
    "subagentFolders": ["findings", "edits"]
  },
  "commands": {
    "plan": "node scripts/release/prep/plan.mjs",
    "export": "node scripts/release/prep/export.mjs",
    "model": [
      { "run": "scripts/release/prep/apply.mjs", "args": ["file-in:edits,undo", "file-in:undo?"] },
      { "run": "scripts/release/prep/notes-check.mjs", "args": ["sha", "out"] },
      { "run": "scripts/release/core-changelog-check.mjs", "args": ["sha", "work"] }
    ]
  },
  "env": { "full": "RELEASE_PREP_FULL", "entries": "RELEASE_PREP_ENTRIES", "promote": "RELEASE_PREP_PROMOTE" },
  "comment": { "marker": "release-prep", "state": ["through", "stable", "entries-checked", "pr"] },
  "commit": { "subject": "Release prep through {through:10}" }
}
```
