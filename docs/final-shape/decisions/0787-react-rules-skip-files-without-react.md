# 0787. The React rule libraries skip files without React, and the react pack's rules relate only what they check

Status: built. Applies to the tsx libraries the react and tanstack-query packs include (`tsx/react-hooks`,
`tsx/react-compiler`, `tsx/react-01`, and, under "The class libraries and jsx-no-undef", `tsx/react` and
`tsx/react-class`) and to four react pack rules.

## Intro

A person's TypeScript checkout of 1,594 code files kept their `.rerail` checks from ever finishing; the react pack was
its slowest part: 253 s cold on one thread, 128 s of it over `src/`, which holds no React and gave no finding, and
all 65 findings in `web/` (65 s alone). The engine evaluates a rule bottom up: a relation is derived over every file
in scope whether or not a finding could use it. Three kinds of work did not depend on React at all:

- `react-hooks-set-state-in-effect`'s `branch_after` related each call of every function to each earlier `if` and
  each branch around the call: 52 s of the rule's 74 s over `src/`, and quadratic in a function's length (a function
  of 4,000 `if`s took 72 s).
- `react-practice-fresh-dependency` ordered the children of every argument and parameter list, and
  `react-practice-selector-returns-new-collection` classified every object and array literal, for every file.
- The React Compiler and Hooks libraries derived, for every node and function of every file, its function
  (`rc_own`), the functions (`rc_fn`, with each function's name, parameters and last return), the climb from every
  node to its function (`rc_hooks_or_jsx`), every literal around a function or reference (`r01_up`,
  `r01_ref_up`), every expression without its parentheses and casts (`deps_bare`) and every two-element pattern
  (`deps_second`).

The file's scope cannot say "imports React": `.scope` is globs, and a `.ts` file holds React code (that checkout's
`web/src/hooks/use-mobile.ts` is a `react-hooks-set-state-in-effect` finding). A condition in a rule's findings does
not help either: the relations below it are derived first.

## Decision

1. **`react_code(d)`** (`tsx/react-hooks`): document `d` holds a JSX element, a Hook call (`hook_call`, the plugin's
   `isHook`: `use`, `useX`, `Foo.useX`), the name `React`, or a string or template whose lower-cased text contains
   `react` (every import, type import, re-export, `require` or `import()` of `react`, `react-dom`, `react-native`,
   `preact`, `@tanstack/react-query`, …).
2. **The libraries' per-node and per-function relations hold rows only in such a file**: `rc_fn`, `rc_own`, the name
   clause of `rc_ref_site`, `r01_literal` (so `r01_up` and `r01_ref_up`), `deps_bare` and `deps_second`.
   `rc_hooks_or_jsx` climbs from the JSX elements and Hook calls (`rc_marker_above`) instead of from every node.
3. **A rule relates only what it checks**: `branch_after` only for a function the rule checks (`checked`); the
   fresh-dependency counts only in a file that lists a Hook's dependencies (`dep_doc`); the selector's collections
   only in a file that calls a store Hook (`snc_doc`).

Why findings cannot change. Every relation gated in 2 relates nodes of one file, so in a `react_code` file its rows
are what they were. Every finding of a rule that reads one of them lies in a `react_code` file, because each of its
clauses joins, in the finding's file, a relation that needs a JSX element or a Hook-named call: `rc_compiled` (through
`rc_hooks_or_jsx`), `rc_render_fn`, `rc_hook_call`, `rc_react_call` and `deps_hook` (whose names are all `use…`),
`hook_call`, `jsx_el`, `jsx_open` or `jsx_prop`. The rules are the react pack's `react-hooks-*` (error-boundaries,
exhaustive-deps, globals, immutability, purity, refs, set-state-in-effect, set-state-in-render, static-components),
`react-jsx-no-constructed-context-values` and `tanstack-query-practice-query-data-copied-to-state`;
`react-hooks-rules-of-hooks` reads only `deps_name`, which is not gated, and the practice rules read none. In 3 each
gate's relation is read only by clauses that join the gate's anchor (the checked function, the dependency, the store
Hook call) in the same file.

Rejected: narrowing the react rules' `.scope` to `.tsx`, `.jsx` and JavaScript (loses findings in `.ts` Hook files);
a rule-level condition on its findings (measured: no change, the libraries' relations are derived below it); an
engine condition on a file's text in `.scope` (a new engine feature for what the libraries can say themselves).

Decision 0777 (a shipped rule's rewrite proved equal for every input) is not on this line, and its tooling needs its
engine's `flatten --doc-keyed`: the argument above and the checks below stand in for it.

## Checked

- Findings are identical before and after (HEAD's libraries and rules against these), with all 51 react rules and the
  tanstack-query rule, on that checkout's `test/` (0), eslint-plugin-react-hooks' samples (1,496), eslint-plugin-react's
  samples (4,142) and typescript-eslint's samples (142); and with the 32 default rules on its `src/`, `web/`
  and whole tree (below). The react and tanstack-query packs' validation (fixtures, `.test` blocks, examples) and the
  react pack's conformance gate pass.
- `test/engine/catalog/react-pack-scale.test.ts`: `react-hooks-set-state-in-effect` over a function of 4,000 `if`s
  and a planted effect ends within a 40 s deadline and reports the planted case (before: past it, 72 s).
- Measured on a 2 vCPU VM, one thread, cold (`runRerailPolicies`, the react pack's 32 default rules):

| the TypeScript checkout | before | after | findings |
|---|---:|---:|---:|
| `src/` (578 files, no React) | 118 s | 63 s | 0 = 0 |
| `web/` (441 files, the React app) | 61 s | 51 s | 65 = 65 |
| the whole tree (1,594 code files) | 227 s | 159 s | 65 = 65 |

## Not done

What a file without React still costs is the libraries every TypeScript rule shares (names and scopes), the engine's
evaluation of the pack in three groups (one per set of guest asks, each deriving those libraries again,
`tools.rs` `policy_groups`), and its climbs, which pass over every node of a file. `tsx/react`'s `pragma_member` and
`tsx/react-class`'s `parent_component` are below.

## The class libraries and jsx-no-undef

After the above, a file without React still paid three React-only relations, measured by profile on that checkout's
`src/` (577 files, no JSX) with the react pack's default rules (CPU of about 32 s in the engine's joins):

- `tsx/react-class`'s `parent_component(n, c)` (read by `react-no-direct-mutation-state`, on by default,
  `react-no-unstable-nested-components` and `react-jsx-no-constructed-context-values`) climbed from every node of
  every file to its nearest function component (`rr_up159`, seeded by `node(_, n, …)`): 3.6 s, and quadratic in a
  file's depth (a call nested 6,000 deep: 61 s and 7 GB for one rule).
- `tsx/react`'s `pragma_member(s, x)` (`React.x`, through `class_component` and `create_class`) read every member and
  subscript expression of every file; the join was 0.25 s, and its misprice set off the planner's exact pair
  statistics (decision 0203) for another 0.9 s.
- `react-jsx-no-undef`'s `tag_root(t, t) :- kind(t, "identifier")` made every identifier a tag's name, so
  `declared_at` searched the scopes around each one: about 2.3 s with the scope relations it pulls in.

Decision:

1. **`parent_component` starts inside a function component**: `fn_component(f, c), within(n, f), nearest(n, f,
   comp_fn), !comp_owner(n, _)`. The engine seeds the climb from the values the rule gives `n` (the nodes below a
   component), not from every node. The rows are the old ones: `nearest(n, f, comp_fn)` with `f` a `comp_fn` already
   implies `within(n, f)`, and `comp_fn` is `fn_component`'s first column.
2. **`pragma_member` starts from the pragma's name**: `pragma_object(w)` is an identifier whose text is its file's
   pragma (`pragma(d, y), text(o, y)`: a lookup by text), maybe in parentheses; the member or subscript expression is
   the one whose object is `w`. Same rows: the old clauses required that object, in the same file.
3. **`react-jsx-no-undef` looks up only tag names**: `tag_part(t)` is a JSX open tag's name or an object inside it
   (`<A.B.C>`: `A.B.C`, `A.B`), and `tag_root` holds only there. The finding reads `tag_root(t, n)` with `t` a tag's
   name, and `declared_at(n, x)` only for such an `n`, so every row it reads is still made. The file's first scopes
   (`top_scope`, `scope_up`, `first_scope`) are made only in a file with a tag (`tag_doc`): `first_var(d, x)` is read
   only for a tag's name in its own file `d`, and each of them relates scopes of one file.

Each is a rewrite with the same rows for every input, not a gate on `react_code`: a class extending a bare
`Component` is a component to eslint-plugin-react with no import of React (its samples have many), so a gate on
React's names would lose findings. Rejected: gating `class_component` and `create_class` on `react_code` (that
loss); moving `react_code` into `tsx/react` to gate `pragma_member` (every rule including `tsx/react` would derive
it, and the lookup by text costs less).

Checked:

- Findings are byte-identical (HEAD e5fad9e504's libraries and rules against these; all 51 react rules and the
  tanstack-query rule, one thread): eslint-plugin-react's samples (4,142), eslint-plugin-react-hooks' samples
  (1,496), typescript-eslint's samples (142), and the TypeScript checkout's `web/` (452), `src/` (0) and `test/` (0).
  With the `tag_doc` gate, `react-jsx-no-undef` alone gives the same findings on each of these and on its whole tree
  (59 on eslint-plugin-react's samples, 4 on the hooks', 0 elsewhere; 93 s before and 34 s after on the first). The
  react and tanstack-query packs' validation and the react pack's conformance gate pass.
- `test/engine/catalog/react-pack-scale.test.ts`: `react-no-direct-mutation-state` over a call nested 6,000 deep and
  a planted class and function component ends within a 40 s deadline with both findings (before: killed at the
  deadline).
- The profiles of `src/` (one thread, the 32 default rules, before the `tag_doc` gate): the engine's evaluation (its
  `wait` phase) took 32.5 s CPU before and 25.9 s after; `rr_up159`, `pragma_member`, `tag_root` and `declared_at`
  hold no rows and cost nothing measurable.
- Measured locally (Apple silicon, one thread, cold, the react pack's 32 default rules, before and after interleaved,
  two rounds; CPU is user + system of the runner and its child; a shared machine, so wall time follows its load
  average, given in brackets; these runs predate the `tag_doc` gate of 3):

| the TypeScript checkout | before: CPU s (wall s) [load] | after: CPU s (wall s) [load] | findings |
|---|---|---|---:|
| `src/` | 76.2 (92) [72], 73.9 (114) [53] | 69.0 (70) [54], 65.7 (89) [33] | 0 = 0 |
| `web/` | 56.4 (61) [43], 45.6 (80) [34] | 56.5 (64) [34], 51.8 (58) [28] | 65 = 65 |
| the whole tree | 200.7 (378) [38], 191.9 (195) [36] | 185.6 (264) [64], 177.4 (314) [28] | 65 = 65 |

On files without React that is about 7 s of CPU less over `src/` and 15 s over the whole tree; `web/`, the React app,
still derives these relations where it has components, and its two rounds differ by more than the change.
