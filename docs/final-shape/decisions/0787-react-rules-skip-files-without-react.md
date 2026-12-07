# 0787. The React rule libraries skip files without React, and the react pack's rules relate only what they check

Status: built. Applies to the tsx libraries the react and tanstack-query packs include (`tsx/react-hooks`,
`tsx/react-compiler`, `tsx/react-01`) and to three react pack rules.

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

What a file without React still costs is the libraries every TypeScript rule shares (names and scopes,
`tsx/react`'s `pragma_member`, `tsx/react-class`'s `parent_component` climb from every node), the engine's
evaluation of the pack in three groups (one per set of guest asks, each deriving those libraries again,
`tools.rs` `policy_groups`), and its climbs, which pass over every node of a file.
