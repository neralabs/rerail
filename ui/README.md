# Dashboard

The browser view the daemon serves (`rerail manage`, `/rerail-manage`, `rerail daemon start --open`). It is plain
JavaScript and CSS with no build step and no framework. `npm run build:ui` (`scripts/build/copy-ui.mjs`) copies it
into `dist/`, and the daemon serves it with client-side routes falling back to `index.html`. It reads only the
daemon's `/api` operations and `/healthz` (`api.js`), after the access routes that connect the browser: the link's
code, and after a daemon restart the challenge this browser's key signs.

- `index.html` is the frame: the top bar over both columns, the sidebar (`#sidenav`), the content column (`#content`)
  and the sheet (`#panel`). `app.js` renders it and routes clicks to the region's actions.
- `frame/` draws the frame: `topbar.js` the top bar (sidebar toggle, the wordmark, which opens Overview, repository
  pill and menu, status with the version, "Pre-release" while it is one, and while there is a release to update to (a newer one, or the pre-release running once promoted to `latest`) "Update available", whose popover gives the
  command to paste into a coding agent's session, `/rerail-update`, with Copy and Details in Settings) and `sidenav.js` the sidebar (Overview, Search rules; under Custom, Custom rules, the repo's custom packs and Create a rule; under Rule packs, one item per language the repository has rules for, with how many of the rules for it are on, the open language's packs set in under it, a pack for no language under its kind, and Add rule packs; History by rule and by session, Merge Assist with how
  many of its conflicts are open and not quiet, Settings).
- `routes.js` holds the routes as pure functions of the URL: `#overview`, `#pack/<id>`, `#language/<id>`, `#created`, `#search`, `#packs`,
  `#packs?review=1`, `#create`, `#history` (`?rule=<id>`, and `?outcome=steered|logged` for its chip), `#sessions`
  (`?filter=violations|declined` for its chip), `#settings` (`?section=about` scrolls to About Rerail), `#merge` (`?conflict=<id>` brings that conflict
  into view, as the session's line links it) and `#rule/<id>`, and the links from before v8 (`#rules`, `#activity`,
  `#rule-packs`). `shell.js` applies them and holds what every view shares: render on demand, the toast and clipboard,
  the theme, the writes, opening and closing the sheet, navigation.
- `actions.js` holds the actions any region may carry (open the sheet, move to a view or repository, a rule's
  switch, a pack's Add and Remove, the time range); `sheet.js` the sheet's own and what a poll loads while it is open.
- `views/` holds one module per view (`overview`, whose banner for a newer Rerail copies `/rerail-update` and whose day-one welcome opens one of the added packs' pages; `pack` for
  the rule lists: a pack page; Custom rules, the rules that come from no pack: the checkout's own `.rerail/rules` and the ones kept on
  this computer; Search rules, every rule of the repository under where each rule lives, which a typed word or a filter narrows; and a language's page, every rule that runs on that language's code, under the pack it lives in; `packs` for the catalog, which opens as cards and lists the packs Rerail suggests for the repository
  first, each with why and one button that adds them all, then the others, and after the installed packs of each the ones only published on npm, each
  with the command that installs it, and the review; `create`, `history`, `sessions`, `settings`, `merge` for Merge Assist) and the pages shown in their
  place (`access`, `no-repo`, `missing`, `not-set-up`, whose one button opens the catalog); `views/index.js` lists them and says what each module exports.
  Merge Assist's page shows, while it is on, its status strip, its Settings (the conflict hook command) and the
  conflicts with work in flight: open ones as cards, those not quiet first and then the newest, a quiet one saying it
  is quiet, with Dismiss (not a conflict) as the one action, then the dismissed ones folded with who dismissed each
  and when. It renders other people's titles, summaries, hunks, names and links as text nodes only, and links a pull
  request only when `safePeerUrl` accepts it.
- `render/rule-changes.js` says what changed in the custom rules kept on this computer, after the fact: a rule added or edited
  from a coding agent's session or a terminal runs as it is set at once, with nothing asked. Overview's notice counts
  such rules added and edited since it was last dismissed (a week back for a
  browser that never dismissed it; kept per repository in the browser's storage); a pack's page names its rules that
  are off while their edited copy runs in their place, and those rows read "Edited"; a rule's Source shows Last edited,
  what an edited copy was edited from and what changed, and on the original a link to its edited copy. A worktree's
  own rule files and other publishers' packs are not counted.
- `render/pack-updates.js` says what a Rerail update did to the rule packs added here, after the fact, over
  `models/pack-updates.js` (no DOM): the record Rerail keeps of each update, read from `packUpdates` on the
  repository's context (`GET /api/repository`), newest first. A daemon that sends no record shows none of it. Overview
  has one notice; a pack's page and a language's page have their own, with one link that ticks New and Updated in the
  rule list's Update filter (`models/rule-search.js`); a row reads "New" or "Updated"; while the filter lists the new
  rules, a line over the table sets them to Log only, back to Steer, or off together; a rule's Source says when it arrived
  or was updated with an update and what the update changed; Settings' About Rerail keeps the last update's record,
  with the rules it removed; History names a removed rule and says the update removed it. The notices, the labels and
  the filter's ticks last 30 days from each update; the record and a rule's details stay. Closing a notice is kept per
  repository in the browser's storage.
- `render/` holds what several views or the sheet share: a rule list's table (Rule · Enforcement · Violations ·
  On/off, as Overview's Most violations; a rule's second line leads with its risk as a label, then its id) and its controls: the search box, the filters as menus of tick boxes, the line of what is applied, and Sort (`rules.js`, `rule-controls.js`); the rows that are not rules: a place's heading on Search and on a language's page, a section's heading on a pack's page, and the line that lists the rest of a folded place (`search-rows.js`); the range control, the repository choices (`repos.js`), the rule sheet (`panel.js`, its
  state and clicks in `rule-sheet-actions.js`, its pure text and prompts in `rule-sheet-model.js`), a rule pack in the
  sheet (`pack-panel.js`: why Rerail suggested it, and until it is added its rules under Start on and Start off), the
  session timeline (`timeline.js`), and a command to copy (`command.js`).
- `state.js` holds the state; `poll.js` refreshes it with what the page needs (`setNeeds`) whenever the daemon's
  change stream (`GET /api/changes`, followed through `api.js`) says something changed, at most every 5 s while changes
  keep coming;
  `repo-rule-counts.js` reads each repository's rule counts; `attachments.js` writes
  rule pack changes in click order, `rule-remove.js` deletes a custom rule kept on this computer from the repository (with Undo:
  the daemon dates the rule it adds back as new, so Undo keeps when it was first added, per repository in the
  browser's storage, and `keepRestoredDates` in `state.js` gives the rules read after that their first date back),
  and `settings-writes.js` writes rule settings. Merge Assist's writes go through `writeMergeAssist` in `poll.js`:
  each answers the checkout's status, which replaces the page's unless a later write was sent, and a read sent before
  the write answered is dropped.
- Pure derivations, without the DOM: `derive.js` (a rule's title, mode, scope and how a pack's rules treat suppression comments),
  `first-open.js` (the Overview: the repository's first-open state, the Steers tally, the Most violations
  ranking, whether a session is live), `models/rule-search.js` (in its own folder, which keeps `ui/` within the 25 files a folder may hold: finding rules across packs: where a rule lives, the languages it runs on, its source and state, the filters each page keeps as its own, the recent searches, the rule table's rows on Search, on a language's page and under a filter, and the menu's rows under Rule packs; `models/languages.js` beside it says which languages a rule runs on and which language a pack is filed under on Add rule packs, over `models/languages.generated.js` (the languages a rule can affect, generated from the Language Registry by `npm run generate:languages`; which languages a rule reads and a pack is for come from the daemon, so the dashboard keeps no table of them)), `pack-model.js` (a rule list's rules as filtered and sorted, the
  whole-pack switch's state, the catalog's kinds, entries and order and the packs suggested for the repository, a pack
  sheet's rules, and what the message after adding a pack says it turns on), `history-model.js` (which rules History by rule lists under
  its All · Log · Steered · Declined chips, each violation in one outcome, and which one it shows), `sessions-model.js` (a session's events as turns and tool
  calls, and the steers its coding agent declined, joined to their cards), `settings-model.js` (coding agent states,
  the install date, and the version: its release notes and whether a newer one is out), `repo-rules.js` (what Settings and the repository menu say of a repository's rule counts) and
  `merge-model.js` (Merge Assist's conflicts and their order, its status strip, readiness checklist and Settings form,
  the sidebar's count, and which pull request links are safe to open).
  `format.js` formats numbers and dates; `dom.js` builds and reconciles elements.
- `css/base.css` styles the frame and the shared pieces, `css/sheet.css` the sheet, and `css/<view>.css` each view.
  `tokens.generated.css` holds the design tokens, generated from Nera's tokens by `scripts/generate/ui/tokens.mjs`;
  `npm run check:ui-tokens` checks them, and that `index.html` links every sheet under `css/`. The dashboard's own
  tokens (titles, outcomes, the inset surface, the page background, shadows) are in one block at the top of
  `base.css`, each a Nera token or a mix of them; no colour literal appears elsewhere in the CSS.

The browser specs in `e2e/` drive it over seeded scenarios (`e2e/README.md`); `test/ui/` unit-tests its pure modules.
