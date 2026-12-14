# Architecture rules

An architecture rule says where code belongs or which way dependencies run: "shared imports nothing above it", "hosts don't
decide what a mode allows; core does", "routes delegate; parse headers in a dependency". Score a candidate by the rework a
reviewer would ask for when it is broken, not by how often it will fire.

## Find the intent

Read these as well as the `standards[]` files:

- `ARCHITECTURE.md`, `docs/architecture*`, `docs/adr/`, `docs/decisions/` and other design docs
- package and folder READMEs, and the docstring or comment at a package's root
- `CODEOWNERS`: folders with different owners are boundaries
- each package's dependency manifest in a monorepo: what depends on what is the layering

Maintainers' review comments are the best evidence: a pull request whose design was sent back and reworked before merge gives
the wrong design, the right one, and the reason. Read them with the GitHub CLI, read-only:

```sh
gh pr list --state merged --limit 100 --json number,title,files
gh api repos/<owner>/<repo>/pulls/<n>/reviews
gh api repos/<owner>/<repo>/pulls/<n>/comments
```

- Look for redirects: "this belongs in", "move this to", "should live in", "we already have", "don't reach into".
- Skip AI review tools, which often post from maintainers' accounts. Long, generic, bulleted feedback is a tool; a short
  redirect the author acted on is a person.
- Keep it only if the merged code follows the comment.
- Never comment, review or push.

If nothing is written, ask: "Which design do you keep sending back in review?"

## Shapes a code rule can check

| Shape | Example | Match | Scope |
|---|---|---|---|
| Dependency direction | "shared imports nothing above it" | the import of a higher layer, as in [code-rules.md](code-rules.md#an-import-boundary) | the lower layer |
| Layer purity | "the agent loop has no filesystem, process or environment access" | a code pattern for the forbidden API | the pure layer |
| A construct in the wrong place | "routes delegate; parse headers in a dependency" | the construct, `inside` the one that must stay thin | files that hold it |
| A cross-cutting change in a shared seam | "add tracing with an interceptor, not by editing the shared transport" | what such a change writes | the shared file only |
| A policy decided in the wrong layer | "hosts don't turn the mode into a tool restriction" | the deciding expression | layers that must not decide |
| One home per thing | "one connector package per provider" | its identifiers or imports outside its home, or a count across files, as in [code-rules.md](code-rules.md#one-per-repository-across-files) | everything but its home |
| Each thing has its counterpart | "every command module has its test" | one file against another, as in [code-rules.md](code-rules.md#a-module-without-its-test-across-files) | both sides |

"Core should own this", "don't duplicate behaviour" and "wrong abstraction" need judgement. Narrow them to one of these shapes
for the construct the review named, or say "I can't check this reliably" and add nothing.

## Write it

1. **Write it for the design, not one pull request.** Use the folders, base classes and helpers the repo uses everywhere, not
   the names one change happened to use.
2. **Match what the wrong design writes.** Rerail reports what an edit adds, not what was in the file before. A rule about where
   code lives must match the code's lines, not only the file's path.
3. **Cover every spelling of the wrong design.** The raw object, the helper that reads from it, a subscripted or aliased type,
   the import. Make each one a place a test expects.
4. **The message says where the code goes and how:** "Read this header in a FastAPI dependency and inject the resolved value,
   instead of declaring and parsing it in the route." Restating the principle ("keep routes thin") is not enough.
5. **Add the reason in a clause** when it isn't obvious: "…enforce mode limits in core, where the session's tools are built, so
   every host gets them."
6. **Exclude what may cross the boundary:** tests, examples, scripts, migrations, generated code, and the owning layer.

## Check it against history

Run this after the tests pass. The pull request's own designs become the rule's tests, so the proof stays with the rule.

1. **For each pull request the rule came from**, add two tests to the rule:
   - `.test first_draft_of_<n> exactly`: the files in the rule's scope as the first draft the maintainers sent back had them
     (`git show <sha>:<path>`), with an `.expect` for each place the wrong design appears.
   - `.test merge_of_<n> exactly`: the same files as merged, with an `.expect` only for what the base commit already had.

   Inline each file. Where one is long, keep what the rule reads and enough around it to parse: a fixture that does not
   parse is withheld from the rule, and reads as passing. It passes when both tests pass. Missing the first draft means it
   doesn't catch what was asked for; reporting the merge means it steers against the accepted design.
2. **Check it stays quiet.** Run it over the repository at the merge commit and the parent of 10 to 20 recent merged pull
   requests that touch its scope:

   ```sh
   git worktree add --detach <tmp>/<sha> <sha>
   rerail rules test <tmp>/<name>.rerail --repo <tmp>/<sha> --json
   git worktree remove <tmp>/<sha>
   ```

   Matches that rise from a parent to its merge are false positives: narrow the rule, and add that code to a test it must
   let through.
3. **With no rejected draft** (intent from docs only), write the wrong design as a test in the repo's real files and style,
   and say so in the read-back.

Put the result above the read-back card: `Checked against history: caught the first draft of #123; quiet on its merge and on 15
recent merged PRs.`

## Steer or Log

- **Steer** when the history check passes and the repo pass matches only real violations.
- **Log** when it matches code the maintainers merged and kept, or can't tell an allowed case from the wrong design. Show the
  person two matches and let them choose.

## Example: a header parsed in the route

```rerail draft
.policy "local:parse-headers-in-dependencies" revision 1
.engine "0.3.0"
.description "Read request headers in FastAPI dependencies and inject the value, not inside route handlers; routes only delegate."
.language python
.mode steer
.scope include "app/routers/**/*.py"
.scope exclude "**/*_test.py", "**/test_*.py"

// A route: a definition decorated with @router.get, .post, .put, .patch, .delete or .api_route.
.decl route(f: node)
route(f) :- kind(f, "decorated_definition"), has(f, d, "decorator"), has(d, a, "attribute"), name(a, n),
    glob("router.{get,post,put,patch,delete,api_route}", n).

.violation RequestInRoute(at: node) "Resolve what you need from the request (a header, state) in a FastAPI dependency and inject that value, instead of taking Request in the route."
// A type that names Request: Request, Request[State].
.decl request_type(t: node)
request_type(t) :- has(t, i, "identifier"), text(i, "Request").
RequestInRoute(p) :- kind(p, "typed_parameter"), field(p, "type", ty), request_type(ty),
    inside(p, f, "decorated_definition"), route(f).

.violation HeaderInRoute(at: node) "Read this header in a FastAPI dependency and inject the resolved value, instead of declaring and parsing it in the route."
HeaderInRoute(c) :- kind(c, "call"), field(c, "function", fn), text(fn, n), glob("{Header,Cookie}", n),
    inside(c, ps, "parameters"), inside(ps, f, "decorated_definition"), route(f).

// The first draft of #123, which the maintainers sent back in review: each way it read the request in the route.
.test first_draft_of_123 exactly
    .fixture "app/routers/runs.py" ```
        from fastapi import APIRouter, Header, Request

        router = APIRouter()

        @router.post("/runs")
        def start_run(body: dict, request: Request):
            source = request.headers.get("x-run-source")
            return handlers.start_run(body, source)

        @router.get("/runs")
        def list_runs(request: Request[State]):
            return handlers.list_runs(request.state.db)

        @router.put("/runs/{run_id}")
        def update_run(run_id: str, source: str = Header("unknown")):
            return handlers.update_run(run_id, source)
        ```
    .expect RequestInRoute at "app/routers/runs.py":6
    .expect RequestInRoute at "app/routers/runs.py":11
    .expect HeaderInRoute at "app/routers/runs.py":15
.end

// The merge of #123: the header read in a dependency and injected. A private helper may still take Request.
.test merge_of_123 exactly
    .fixture "app/routers/runs.py" ```
        from typing import Annotated
        from fastapi import APIRouter, Depends, Request
        from app.dependencies import get_run_source

        router = APIRouter()

        @router.post("/runs")
        def start_run(body: dict, source: Annotated[str, Depends(get_run_source)]):
            return handlers.start_run(body, source)

        def _client_ip(request: Request) -> str:
            return request.client.host
        ```
    .fixture "app/dependencies.py" ```
        from fastapi import Header

        def get_run_source(source: str = Header("unknown")) -> str:
            return source
        ```
.end
```

The first draft's test is the design the maintainers sent back, each way it read the request; the merge's test is what they
accepted. The near miss is the private helper that takes `Request` but isn't a route. `app/dependencies.py` is outside the
scope; it's where the steer sends the code. A route is found by the dotted name of its decorator (`router.post`), not by the
decorator's text: see [Matching](code-rules.md#matching).
