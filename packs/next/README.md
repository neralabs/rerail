# Rerail rule pack: Next.js

**Linter-equivalent to @next/eslint-plugin-next 16.3.8.** Each rule flags what the original flags, bar declared differences. [What this means](../../docs/rule-packs.md#linter-equivalent).

21 code rules for Next.js projects, ported from `@next/eslint-plugin-next` 16.3.8. Each is scored against the
plugin's own findings on the plugin's rule tests and on their rename variants (`holds-under-rename`), and against the
labelled lines of real-code samples ([docs/upstream.md](../../docs/upstream.md#samples)), through the engine's
production workspace path, by the conformance check ([conformance/README.md](../../conformance/README.md#the-gate)); no
disagreement is declared today, so the pack has no `divergences.json`.

The pack also ships 2 rules of Rerail's own for the App Router, `next-practice-*`, written in `.rerail`, both on;
they are no ports and nothing scores them against a tool
([Rerail's own App Router rules](#rerails-own-app-router-rules)).

The pack follows the [pack structure and validation contract](../../docs/pack-format.md): it is checked by
`npx vitest run test/engine/catalog/packs.test.ts -t "pack next"`.

| Path | What |
|---|---|
| `pack.json` | The pack (`rerail.rule-pack/v1`): each rule's document, title and group; six ported rules and every practice rule carry examples |
| `rules/` | The rules, written in `.rerail`, one `<id>.rerail` per rule, and in `lib/` the generated table one of them includes: the ported rules' translations (the JSON rules they replaced are kept, for the translation suite, in `docs/rule-syntax/packs/next/originals/`) and the practice rules (written by hand; each opens with a comment on what it matches and leaves alone) |
| `upstream/next-practice/` | `UPSTREAM.md` and `test-data.lock` for the practice rules' cases: one small repository per rule, shipped rule or candidate, under `authored/<id>/`, where a line ending in `// caught` (`# caught` in text files) must be reported, no other line may be (the rule file's `.test cases exactly`). The cases are pack test data in S3, not in git; `npm run fixtures:pull -- --pack next` fetches them |
| [`NOTES-next.md`](NOTES-next.md) | Aggregate acceptance evidence and generic matching limitations; identifying disclosure evidence is private |
| [`ENGINE-GAPS.md`](ENGINE-GAPS.md) | Engine gaps found while writing and measuring the practice rules, with repros and the rules each affects |
| `conformance.json` | Each ported rule's upstream rule, how findings compare, and the capabilities it exercises, the shipped rules first and then the candidates; the pinned plugin |
| `upstream/eslint-plugin-next/` | The plugin's copied rule tests (`tests/`) and the cases extracted from them (`fixtures/`, their rename variants under `fixtures/renamed/`), its expected findings (`fixtures.expected.json`) and case list (`fixtures.cases.json`), the generator (`generate.mjs`), and the lock naming its real-code samples (`samples.lock`) with their sources and licences (`SAMPLES.md`). The tests, cases and expected findings are pack test data, derived from the pins (`npm run fixtures:derive`) and archived in S3; `npm run fixtures:pull` fetches them and the samples |
| `candidates/` | Not published. Ports that cannot pass their fixtures yet or that fail the conformance check (none today; scored through `conformance.json`, never gating), Rerail's own rules that have not passed the bar on apps they were not tuned on (`rules/`, with their details in `candidates/README.md`; their cases are under `upstream/next-practice/authored/`), and the Next fact model's probes (`probes/`) |
| `licenses/next.js/` | Next.js's licence and `UPSTREAM.md`, per upstream repository: its source, the patterns of the files taken and how (each file's provenance is `provenance.json` in the tool's test-data archive) |

The ported rules' JSON originals (`docs/rule-syntax/packs/next/originals/`), `conformance.json`'s rule list, the ported
rules' entries in `pack.json`, the port candidates and the probes are generated, offline, by
`scripts/generate/packs/next-policies.mjs` and `next-probes.mjs` ([scripts/generate/README.md](../../scripts/generate/README.md));
the shipped `.rerail` rules are written by hand:

```sh
node scripts/generate/packs/next-policies.mjs
node scripts/generate/packs/next-probes.mjs
```

Taking a new snapshot is a maintainer deriving the pack's test data from its pins and publishing it
([docs/upstream.md](../../docs/upstream.md#take-a-new-snapshot)); a pull request carries it only as a publish request
under `upstream/eslint-plugin-next/publish/`. The recipe
(`scripts/pack-data/recipes/next.ts`) runs `upstream/eslint-plugin-next/generate.mjs` against the pinned plugin (Node
23.6 or later):

```sh
npm run fixtures:derive -- --pack next
npm run fixtures:stage -- --pack next    # copy what changed into upstream/eslint-plugin-next/publish/
```

Scoring one rule, shipped or candidate, with every false positive and false negative printed:

```sh
node --import tsx conformance/languages/cli.ts --pack next --rule next-no-img-element --fixtures
```

## Rerail's own App Router rules

The 2 `next-practice-*` rules are Rerail's own; none is a port of a linter rule. Each is advice for the App Router
that the Next.js docs give and that no linter checks. A rule was written when at least two sources state the advice or
the failure, one of them the Next.js or React docs (the others are the Next.js source, its issues and blog); when
breaking it causes an outage or a security hole; and when no existing lint rule makes the same check. The tools
checked were `@next/eslint-plugin-next` (whose rules this pack ports), eslint-plugin-react-server-components,
eslint-plugin-import's `no-restricted-paths`, secret scanners (gitleaks, TruffleHog), Semgrep's Next.js patterns and
Next.js's own build errors; ideas that a build error or the type checker already catches were dropped
([NOTES-next.md](NOTES-next.md#dropped-candidates)).

Each fires only in a package that uses Next.js: the nearest package.json above the file lists `next` (dependencies,
devDependencies or peerDependencies). A folder named `app/` is no proof (React Router 7, Remix and Vite apps have
one), and `'use server'` is React's; each rule's cases hold a React Router 7 app with the same shapes, left alone. A
shared package whose package.json does not list next is not read.

Each rule reads the repository's TypeScript and JavaScript files and follows the repository:
redirect-in-try from a call inside a `try` into the top-level workspace function it calls, to a `redirect()` or
`notFound()` there, resolving imports through the engine's TypeScript resolution (relative specifiers, the tsconfig's
`paths`); revalidate-unknown-target reads the route folders on disk (every `app/` and `pages/` beside a package.json
or in its `src/`). Each dialect's run (`.ts`, `.tsx`, `.js`) reads the others' files as text, so a join that needs
another dialect's syntax tree is missed ([ENGINE-GAPS.md](ENGINE-GAPS.md)); each rule's details below say what it
misses.

| Rule | Starts | Mode | Catches | Test set #3: 41 apps | Test set #2: 37 apps | Test set #1: 20 apps | Tuning: matches (repos) on the 33 corpus apps | Held-out: 8 apps |
|---|---|---|---|---|---|---|---|---|
| `next-practice-redirect-in-try` | on | Steer | `redirect()`, `notFound()` and the like inside a `try` whose `catch` swallows them, or a `.then()` whose `.catch()` does | 6 of 6 real (1 app) | 2 of 2 real (1 app) | 0 | 4 (2), 4 of 4 real | 0 |
| `next-practice-revalidate-unknown-target` | on | Steer | `revalidatePath` of a route the app does not have or of an untyped pattern | 19 of 19 real (2 apps) | 0 | 0 | 28 (3), 28 of 28 real | 1, unclear (a locale-less path under an i18n rewrite) |

Matches are observed findings, not proof of exploitability. [Measurement notes](NOTES-next.md) retain aggregate
decisions and generic false-match shapes. App identities, commits and source locations are kept privately for
coordinated disclosure.

redirect-in-try and revalidate-unknown-target start on and steer: every match on apps they were not tuned on was real
(8 of 8 in 2 apps; 19 of 19 in 2 apps). To change a rule's mode or turn it on or off, use its switch in the Next.js
pack's page in the dashboard, or `repository_settings_set` ([rule scoping](../../docs/rule-scoping.md#management-surfaces)).

### How the rules were measured

Five sets were kept apart: a 33-app tuning corpus, 8 held-out generalization apps, then frozen sets of 20, 37 and
41 apps. A set becomes tuning data for a rule after its false matches inform a fix.

The bar: a rule ships on only when more than 90% of its matches on apps it was never tuned or fixed on are real. Per
rule, test set #1 counts when the rule was not tuned on it, test set #2 when it was not fixed against its findings,
and test set #3 always. A rule below the bar does not ship: it waits in `candidates/`, its precision and false shapes
stated. Promoting a candidate, or keeping a rule on, takes at least 5 judged matches in at least 2 apps; a candidate
under that floor with no false match stays a candidate. After test set #3, redirect-in-try and revalidate-unknown-target
moved from `candidates/` and start on; server-action-without-auth (8 of 13 real, 62%) and middleware-not-applied (1 of
2, 50%) fell below the bar and moved back to `candidates/`, where the other 8 App Router rules wait
([candidates/README.md](candidates/README.md#candidates)).

Not run: lobehub/lobe-chat on test set #1, where the run stopped at the engine's content-store hard limit after 933 s
([ENGINE-GAPS.md](ENGINE-GAPS.md#17-a-large-app-fills-the-content-store)); chatbotxio/chatbotx on test set #2 and
osmosis-labs/osmosis-frontend on test set #3, stopped past the 5 GB memory guard or 50 minutes. Each set's numbers are
for its other apps.

## Rule details

What each rule matches beyond its one-line description: exact matching, edge cases, upstream settings and known divergences.

The 21 sections that follow first are ports of `@next/eslint-plugin-next` 16.3.8 (rule `@next/next/<name>`). Note: the JSON originals are generated by `scripts/generate/packs/next-policies.mjs`, which prefixes each description with the upstream version and rule code (line ~140); re-running it overwrites the originals' rewritten descriptions unless the generator is updated too. The shipped `.rerail` rules carry their own `.description`. The 2 `next-practice-*` sections after them are Rerail's own rules.

### `next-google-font-display`

Matches a `<link>` whose literal `href` is a Google Fonts CSS URL (`https://fonts.googleapis.com/css...`) whose query has no `display` parameter, or has `display=auto`, `block` or `fallback`.

### `next-google-font-preconnect`

Matches a `<link>` whose literal `href` starts with `https://fonts.gstatic.com` and whose `rel` is not the literal `"preconnect"`.

### `next-inline-script-id`

Matches an element named by the first local name that an import from `next/script` binds, with children or `dangerouslySetInnerHTML` and no `id`. Attributes and the keys of object-literal spreads count; any other spread makes the element uncheckable (no finding).

### `next-next-script-for-ga`

Matches a `<script>` with a literal `src` containing the Google Analytics or gtag URL, or whose `dangerouslySetInnerHTML` object's first property is a template literal whose first quasi contains the GA or GTM script URL.

### `next-no-assign-module-variable`

Matches any variable declaration with a declarator whose identifier is `module`, including a `for…of` or `for…in` head such as `for (const module of mods)`, reported at its keyword as upstream does.

### `next-no-async-client-component`

Only after a top-level `"use client"` statement. Matches an `export default async function` with a capitalized name, or the first top-level declaration of the capitalized name that `export default` exports when it is an async function or a variable initialized with an async arrow.

### `next-no-before-interactive-script-outside-document`

Matches an opening element named by the default import of `next/script` with a plain `strategy="beforeInteractive"`, unless the path contains `/app/` or its segment after the first `pages` has a name starting with `_document`.

### `next-no-css-tags`

Matches a `<link>` with `rel="stylesheet"` and a string `href` that does not start with `http(s)`.

### `next-no-document-import-in-page`

Matches an import from `next/document` unless the part of the path after its last `pages` is empty or starts with `/_document`.

### `next-no-duplicate-head`

Flags every `<Head>` child of a returned element after the first, in a `return` inside a class extending the default import of `next/document`.

### `next-no-head-element`

Matches a `<head>` opening element unless the file's path contains `app/`.

### `next-no-head-import-in-document`

Matches an import from `next/head` in a file whose path, between its first and second `pages`, names a document (name starts with `_document`, or `/_document/index`).

### `next-no-img-element`

Matches an `<img>` opening element with attributes that is not a direct child of `<picture>`, unless the file is an app-dir metadata image route (path relative to the ESLint cwd matches `^(src/)?app/` and `/opengraph-image|twitter-image|icon.<ext>`). The violation message is upstream's plus Rerail additions: what `<Image />` needs (`width` and `height` or `fill`; a matching `images.remotePatterns` entry for a remote `src`) and the eslint-disable comment that keeps `<img>`.

### `next-no-location-assign-relative-destination`

Matches an assignment to `location.href` (or `window`/`globalThis`/`document`/`self` `.location.href`) or a call of its `assign()`, whose value's static string prefix is a relative URL.

### `next-no-page-custom-font`

Matches a `<link>` whose literal `href` is a Google Fonts CSS URL, unless the file is `pages/_document` (last `pages` piece starts with `/_document`) and the link is inside the default-exported component. Two clauses: outside `_document` ("only loads for a single page"), and inside `_document` but outside the default-exported component ("outside `<Head>` disables font optimization").

### `next-no-script-component-in-head`

Matches a `<Head>` element with a direct `<Script>` element child, in a file that imports `next/head`.

### `next-no-styled-jsx-in-document`

Matches a `<style>` opening element with a `jsx` attribute in a file whose path, between its first and second `pages`, names a document.

### `next-no-sync-scripts`

Matches a `<script>` opening element with a `src` attribute and neither `async` nor `defer`.

### `next-no-title-in-document-head`

Matches the first `<title>` element child of a `<Head>` element, in a file with an import from `next/document` that binds the local name `Head`.

### `next-no-typos`

Matches an exported function or variable whose name is one edit away from `getStaticProps`, `getStaticPaths` or `getServerSideProps`, in a file whose segment after the first `pages` is non-empty and not under `/api`.

### `next-no-unwanted-polyfillio`

Matches a `<script>` (or the first local name an import from `next/script` binds) with a plain string `src` on a polyfill.io host whose first `features` parameter lists a feature Next.js already polyfills.

### `next-practice-redirect-in-try`

Rerail's own rule, not a port. `redirect()`, `permanentRedirect()`, `notFound()`, `forbidden()` and `unauthorized()`
from `next/navigation` never return: they throw a Next.js control-flow error that Next.js itself catches to send the
redirect or the error page. A `try` around the call whose `catch` does not rethrow swallows it: a Server Action returns
its error result instead of redirecting, a page renders its error UI instead of the 404, and an auth redirect falls
through to the code after the try/catch.

It matches:
- a call of one of the five functions (imported by name, renamed, or through `import * as nav`) in a `try` body whose
  `catch` neither throws its own parameter nor names `unstable_rethrow`, `isRedirectError`, `isNotFoundError`,
  `isNextRouterError`, `isHTTPAccessFallbackError`, reads the caught error's `digest` (`e.digest`, not
  `hash.digest("hex")`), or holds a `NEXT_REDIRECT`/`NEXT_NOT_FOUND`/`NEXT_HTTP_ERROR` string;
- the same call in a callback the try runs before going on (`.map`/`.forEach`/… callbacks) or awaits
  (`await res.then((r) => notFound())`, `await prisma.$transaction(async (tx) => redirect(…))`);
- a catch that throws a different error (`throw new Error("failed")`): the redirect becomes an error page;
- a catch that returns under an `instanceof Error` guard before its rethrow (`if (e instanceof Error) return { error:
  e.message }; throw e`), or rethrows only non-Errors (`if (!(e instanceof Error)) throw e`): Next.js's control-flow
  errors are `Error`s, so they are swallowed;
- an inner try that rethrows inside an outer try that swallows;
- the same call in a `.then()` callback of a promise chain whose next `.catch()` callback (a function literal) does
  not rethrow (`await save().then(() => redirect(…)).catch(() => null)`), with its own message (code
  `RedirectInPromiseCatch`);
- `redirect()`/`permanentRedirect()` in such a try inside a callback of a `'use client'` file (an event handler such
  as `onDelete`): reported with its own message (code `RedirectInClientHandler`), which steers to `useRouter().push()`
  in the success path, since Next.js supports `redirect` in Client Components only while rendering;
- a call, in such a try body, of a top-level workspace function whose own body calls one of the five
  (`await requireUser()` where `lib/auth.ts#requireUser` redirects to /login), declared in the same file or imported
  through a relative path or the tsconfig's `paths` (the engine's TypeScript resolution, not through a re-export).

It leaves alone: `catch (e) { unstable_rethrow(e); … }`, `catch (e) { if (isRedirectError(e)) throw e; … }`, and any
catch that rethrows its parameter (`if (e instanceof ZodError) return …; throw e`); a catch that ends by calling the
same function again (`try { if (!ok) notFound() } catch { notFound() }`); a `.catch()` callback that rethrows; the
call after the try/catch, in the `catch` or `finally`, or in a `try … finally` with no catch; a closure the try only
defines (`const go = () => redirect("/")`); `NextResponse.redirect(url)` and other libraries' `redirect` (only
`next/navigation`'s throws); workspace helpers that never call the five functions; tests, stories, fixtures and
generated code.

**Gaps:** a catch that rethrows through a helper (`handleError(e)` that throws `e`) counts as swallowing; a promise
`.catch(handler)` is read only when its callback is a function literal; a rethrow anywhere in the catch counts as
rethrowing, even when it only covers other errors (the `instanceof Error` guard aside); helpers are followed one call
deep and only into top-level functions; next-auth's `signIn`/`signOut` (which also throw `NEXT_REDIRECT`) and a
`finally` that returns are not seen; a helper in a `.ts` module called from a `.tsx` file is missed (the lane gap).

**Sources:**
- Next.js docs, [`redirect`](https://nextjs.org/docs/app/api-reference/functions/redirect): "In Server Actions and Route Handlers, redirect should be called **outside** the `try` block when using `try/catch` statements." and "`redirect` throws an error so it should be called **outside** the `try` block when using `try/catch` statements."
- Next.js docs, [`unstable_rethrow`](https://nextjs.org/docs/app/api-reference/functions/unstable_rethrow): "calling the `notFound` function will throw an internal Next.js error and render the `not-found.js` component. However, if used inside the `try` block of a `try/catch` statement, the error will be caught, preventing `not-found.js` from rendering" and "This method should be called at the top of the catch block, passing the error object as its only argument. It can also be used within a `.catch` handler of a promise."
- [vercel/next.js#55586](https://github.com/vercel/next.js/issues/55586), "Next Redirect - Server action redirects do not execute when inside try / catch blocks"; [vercel/next.js#59930](https://github.com/vercel/next.js/issues/59930), "redirect inside try/catch block in server action throws NEXT_REDIRECT error".

### `next-practice-revalidate-unknown-target`

Rerail's own rule, not a port. It matches, outside test files, calls of next/cache's `revalidatePath` (imported by
name, renamed, or through `import * as`), in two shapes (the tag half, `revalidateTag`/`updateTag` of a tag nothing
assigns, is the candidate
[`next-practice-revalidate-unknown-tag`](candidates/README.md#next-practice-revalidate-unknown-tag), split off so it can log
while the engine keeps `.ts` and `.tsx` apart):
- **A path no route renders** (code `UnknownPath`). The first argument of `revalidatePath` is a static string starting
  with `/` (a file-local constant too) or a template whose substitutions hold no `/`. It is matched against the route
  files on disk: every `app/` and `pages/` folder where Next.js looks for one, beside a package.json or in that
  package's `src/`, at any depth (dot, dependency, build and `public/` folders aside), whose parent folder holds the
  calling file (private `_folders`, dot folders and `node_modules` skipped).
  A folder counts when it holds `page`, `route` (a URL renders it) or `layout`, `template`, `default`, as
  `.js/.jsx/.ts/.tsx` or `.md/.mdx`; under `pages/` every non-`_` file is a page. Without a type, or with `'page'`, the
  path must be a page or route handler; with `'layout'`, any folder holding route files or above one. `(group)` and
  `@slot` folders are no URL segment, but a pattern may name a group exactly (`/(site)/blog/[slug]`); `[x]` takes one
  segment (not a `(group)` the path names), `[...x]` one or more, `[[...x]]` none or more; a `${…}` path segment takes
  one or more route segments; a trailing `/` is ignored. Reported when nothing matches and at least one route was
  found for the call.
- **An untyped pattern** (code `UntypedPattern`). A path (static, or a template's static segments) holding a
  `[segment]` with no second argument: Next.js warns "This has no effect by default".

It leaves alone: paths that are not static (`revalidatePath(path)`, `` `${base}/x` ``, nested templates,
`revalidatePath(p, type)` with a computed type); `/blog/page` when `[slug]` may be `"page"`; a call with no `app/` or
`pages/` above it (a shared package whose app lives elsewhere); same-named functions that are not next/cache's; test
files and browser-test folders (`*.test.*`, `__tests__/`, `e2e/`, `playwright/`, `cypress/`). A route folder named
`test/` or `tests/` is app code and is checked.

**Gaps:** locale prefixes a middleware adds or rewrites (`/invoices/1` matches `app/[locale]/invoices/[id]`, `[locale]`
taking `"invoices"`; with an i18n middleware's rewrite strategy, `/teams` against `[locale]/(app)/teams` is reported);
rewrites in next.config (a source path is reported only when no route happens to match it); a `[slug]` pattern
against an `[id]` folder counts as a match; an `app/` in a folder without a package.json, or more than twelve folders
down (a bound the engine needs to see the walk end). Routes are read from disk, so this rule has no lane gap.

**Sources:**
- Next.js docs, [revalidatePath](https://nextjs.org/docs/app/api-reference/functions/revalidatePath): "Do not append `/page` or `/layout`, use the `type` parameter instead." / "If `path` contains a dynamic segment, for example `/product/[slug]`, this parameter is required." / "When using rewrites, you must pass the **destination** path (the actual route file location), not the source path that appears in the browser's address bar." / "This is because `revalidatePath` operates on the route file structure, not the URL visible to users."
- Next.js source, [spec-extension/revalidate.ts](https://github.com/vercel/next.js/blob/canary/packages/next/src/server/web/spec-extension/revalidate.ts): "Warning: a dynamic page path "${originalPath}" was passed to "revalidatePath", but the "type" parameter is missing. This has no effect by default".

## The corpus

App identities, source commits and finding locations are retained privately for coordinated disclosure. Aggregate evidence is given above.

