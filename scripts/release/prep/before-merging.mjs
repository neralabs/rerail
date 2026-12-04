// The Release pull request's "Before merging" checklist (docs/release.md, "Before merging"): release-version.mjs ends the
// pull request's description with it, and the release-prep plan step hands it to the model, which reports on each item.
// A module of its own, without dependencies, so the plan step reads it without running release-version.mjs.

/**
 * What whoever merges the Release pull request confirms first, each a box to tick in its description. A pull request's
 * author confirms the same of their own change (.github/pull_request_template.md); this is the check of the release
 * as a whole.
 */
export const BEFORE_MERGING = [
  "**Release notes.** The notes above are accurate and complete, and each says what changed for the person upgrading.",
  "**Documentation.** `README.md` and `docs/` are accurate for what this releases: nothing merged since the last release left them behind.",
  "**`context7.json`.** Its folders, exclusions and rules match the docs and commands as they are now, so AI tools pull current Rerail docs.",
  "**Skills and slash commands.** `skills/`, `plugins/*/skills/` and the `/rerail-*` commands in `src/harness/rerail-commands.ts` name only commands, flags and output this release's CLI has, and describe its engine as it is: the rule format, what a rule can match, the languages it parses. Running them comes before promoting.",
  "**`docs/internal-testing.md`.** It lists exactly the features in internal testing, and marks each one graduated or removed.",
  "**Scrub.** No internal name, customer name, internal URL or old product name (such as \"Tempo\") in the code, the docs, or the commit messages and pull request text since the last release. `npm run check` catches only internal ticket IDs and a few stale paths in tracked files.",
  "**npm package pages.** `README.md`, and `keywords` and `repository` in `package.json`, are current for core and every pack.",
];
