# 0788. A pack's rules share their libraries across dialects, never two library files that declare one relation, and guest copies climb from guest nodes alone

Status: built. Changes decision 0168's grouping (`tools::policy_groups`) and decision 0058's guest copies
(`hiding::hide`).

## Intro

A person's 1,769-file TypeScript repository (99 rules of the complexity, javascript, typescript and react packs) kept
their `.rerail` checks from finishing. Decision 0787 cut the react rules' own work; three engine costs were left.

1. **Groups split by dialect set.** `run-policies` runs a batch's policies of one language as one pack (0168), one run
   a dialect. `Joined::group` grouped policies only when the dialects with files in their scopes were equal. The
   typescript pack's `.ts`-only rules read `[typescript, tsx]`; its `**/*` and vitest rules also take `.mjs` and read
   `[typescript, tsx, javascript]`. So they were two packs, and the libraries both include (names and scopes,
   `deparen`, `estree_parent`, the climbs) were derived twice over the same `.ts` files. Aligning the scopes by hand
   took the typescript pack on that repository's `test/` from 55.6 s to 41.8 s (decision 0787's VM).
2. **A pack holding two library files that declare one relation is refused.** `corpus::combine` holds a pack's
   libraries once and refuses two files that declare one name ("declared by two library files of the run"); the
   group's policies then each run alone. `tsx/typescript-04` (the vitest rules) and `tsx/react-class` both declare
   `member_named`; `tsx/next` and `tsx/react` both declare `superclass`. Grouping across dialects put such files in one
   pack: the four packs over eslint-plugin-unicorn's samples went from 22 s to 58 s, and the javascript pack's
   validation timed out. The same refusal already hit the old grouping wherever such rules had the same dialects
   (next and react rules on a tree of `.ts`, `.tsx` and `.js` files).
3. **Guest copies climbed from every host node.** Hiding copies a relation read with a guest's node
   (`rr_in_<grammar>_<column>_<relation>`) and seeds the copied column as the guest's. The copy's rules had no bound
   there: `tsx/names.rerail` reads `eslintDirective` guests (`/* global x */`), and the copy of a library's climb,
   `rr_in_eslintDirective_1_rr_up23`, climbed from each of the host's 1.3 million nodes of `test/` to its scope:
   5.8 s of `vitest-no-focused-tests`' 25 s. Its readers read it with a guest's node only.

## Decision

1. **Policies group on language and guest asks** (`Joined::group`), not on their dialect set: a pack's dialects are
   its members' together, in the order a policy alone runs them (the language's own first). Each dialect's run holds
   the members with files of that dialect in scope (`run_pack`, `PolicyGroup::reads`), as each alone runs it; a
   member's findings are its runs' together. A policy with files of no dialect in scope runs as written and groups
   only with such policies.
2. **No group holds two library files that declare one relation** (`Joined::clashes`): `rr::Grouping` carries each
   included library file with the relations it declares (`core.rerail`'s left out), kept with the rest of the grouping
   by a session; a policy joins the first group of its language and asks whose files declare none of its files'
   relations, else a new one. Each policy still runs in a pack.
3. **A guest copy's rules are bounded to guest nodes** at their seeded node columns (`hiding::guests_seeded`): each
   at least the first guest document's first node (`GUEST_KEYS << 32`), as an O110 clone's negated guest variable
   is. A document column is left as it is (an annotation's node is in its host's document). Copies folded into their
   originals (`fold_own`) drop their rules, the bound with them.

Why findings cannot change. 1: each member runs in the dialects it ran in alone, and its findings are split back by
its policy id (0168); a pack's members only share relations the libraries define once. 2 only splits groups. 3: a
copy is read only where the reader's variable is a guest's node of the copy's grammar (`definite`, O110), and every
guest node is at or past `GUEST_KEYS << 32`, so a row the bound drops is never joined.

Rejected: renaming `member_named` and `superclass` in the libraries (fixes today's two clashes; any library or a
person's own could declare the next one, and the batch would run alone again); merging only groups whose dialects
nest (still meets the clash); keeping dialect-set grouping and fixing only the copies (leaves the double work).

## Checked

- Findings byte-identical (sorted `runRerailPolicies` findings, the same build with the change off and on) for every
  rule of the typescript pack over typescript-eslint's fixtures (14,507) and eslint-plugin-vitest's (377), the react
  pack over its fixtures (3,053), the javascript pack over eslint-plugin-unicorn's (304) and a third of eslint's
  (8,154), the four packs together over all of these (4,024), and the default rules on that repository (below).
- Tests: `tape_tests::a_batchs_policies_of_several_dialects_run_as_one_pack_a_dialect` (one pack of three, the
  `.js`-only policy in JavaScript's run alone; before `[2, 1, 2]`),
  `tape_tests::policies_whose_libraries_declare_one_relation_run_in_two_packs` (before: one refused pack, every
  policy alone), `hiding::tests::a_copy_for_a_guest_climbs_from_the_guests_nodes_alone`.
- With the final build: the typescript, react and javascript packs' conformance gate (`conformance:languages --check
  --pack`, 0 blocking failures) and the typescript and javascript packs' validation (`packs-rerail`, which timed out
  for javascript while grouping still met the clash) pass.
- Timings, cold, on a local Apple-silicon machine shared with other workers' builds; before and after are the same
  build with the changes switched off and on (a measurement switch, since removed), run back to back, the load
  average (1 min) noted. "Grouping" is change 1 and 2 alone; "after" all three.

| Corpus, rules | threads | before | grouping | after | findings |
|---|---:|---:|---:|---:|---:|
| the TypeScript repository, whole tree, the 4 packs' 99 default rules | 1 | 898 s (load 20) | 309 s (load 6) | 275 s (load 6) | 1,935 = 1,935 |
| the same, again | 1 | 670 s (load 10) | | 351 s (load 24, beside a build and tests) | 1,935 = 1,935 |
| the TypeScript repository's `test/`, typescript pack's 23 default rules (2 rounds) | 1 | 46.3 s, 46.8 s | 32.3 s, 31.8 s | 29.1 s, 28.9 s | 58 = 58 |
| the TypeScript repository's `web/`, react pack's 32 default rules | 1 | 40.6 s | | 39.5 s | 65 = 65 |
| eslint-plugin-unicorn's fixtures, the 4 packs' default rules | 4 | 16.1 s (load 23) | | 14.7 s (load 22) | 252 = 252 |
| a third of eslint's fixtures (2,358 files), the 4 packs' default rules | 4 | 58.7 s (load 47) | | 24.1 s (load 39) | 920 = 920 |

  On the TypeScript repository the old grouping put the vitest rules (`tsx/typescript-04`) and the react class rules
  (`tsx/react-class`) in one pack of 57: it was refused for `member_named`, and the 57 ran alone, most of the
  before column. Without the clash check, grouping across dialects did that on the eslint fixtures too (124.6 s
  before, 290.0 s grouped, in an earlier pair of runs); with it, no pack of these runs was refused.

## Not done

The react pack still splits into groups by guest asks (26/5/1 programs), and a policy whose clauses ask for guests
runs alone: a pack makes one set of guests for all its programs (0168).
