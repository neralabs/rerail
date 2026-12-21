# Journey review

A page per reviewed journey, for design and product: each step a person or coding agent takes, how long the product
took to answer, how many interactions it needed, and how both compare with the step's performance budget. The pages
come out of every journeys run, as the workflow artifact `journeys-review`. Main's latest nightly review (the journeys
on the canary build, `release-canary.yml`) is also served, unlinked and unindexed, at
https://neralabs.github.io/rerail/journeys/: the docs site (`.github/workflows/docs-site.yml`) builds again each time a
canary run on main ends.

Terms:

- **Step**: one action a person or coding agent takes in a journey, and the product's answer to it. Not a vitest
  `it()`: one `it()` holds several steps, and most of its calls are checks no person makes.
- **Response time** (latency): from the action to the product's answer, measured where the product answers: a
  command's start to its exit, a hook's spawn to its answer (for a coding agent's tool call, the hooks before and after
  the call, not the turn's prompt or end), a dashboard link opened until the view is drawn.
- **Interactions**: commands typed, set-up questions answered, dashboard clicks, the coding agent's tool calls.
- **Performance budget**: per step, an **optimal** and an **acceptable** threshold for each measure
  (`steps/<journey>.ts`, from the shared values in `budgets.ts`).
- **Step score**: the sum of the step's points, one measure at a time, against its budget (below). A person may set
  it instead, and the page says so.

## What is derived, captured and authored

| On the page | Where it comes from |
| --- | --- |
| The journey's short name (`Rule Creation`) and title; who, goal, the mistake; each step's title, where, what was done, what was expected | Authored in `steps/<journey>.ts` |
| Each step's input: the command, set-up answer, prompt, agent call or dashboard control, as it is typed | Authored in `steps/<journey>.ts` (`input`), from the journey's code |
| Budgets | Authored in `steps/<journey>.ts` and `budgets.ts`; design and product own the values |
| Response time, interactions, where a steer came, on each platform | Captured by `recorder.ts` during the run |
| Rerail's output: a command's output, or a hook's answers split into what the person is shown (`systemMessage`) and what the agent is told (`additionalContext`), with the hooks that said nothing counted | Captured, then redacted |
| Dashboard screenshots and their pins | Captured with Playwright: a viewport shot, each pin beside the element the step names |
| Each measure's points and the step's score | Derived (`compare.ts`); a person's score in `steps/<journey>.ts` replaces the score |
| The fix | Authored in `steps/<journey>.ts`; a step that needs one and has none says so |
| What hurts most, what would make it happy | Up to five steps that failed or went over budget, lowest score first, then furthest over budget; their fixes |

Each measure gives the step points, and the step's score is their sum. Every platform is held to the same budgets.

| Measure | Points |
| --- | --- |
| Result | +1 for the expected output; a failed step scores −2 on its own, whatever its other measures |
| Response time | +1 within optimal, 0 within acceptable or not measured, −1 over budget |
| Interactions | +1 within optimal, 0 within acceptable, −1 over budget |
| Steer, where the budget has one | +1 at the edit's result, 0 late or not measured, −1 none |

A step's card shows a badge per measure with its points and why (`Optimal response time +1`), its value and budget in the
badge's tooltip, then the step's score. A step the run never reached scores 0 and has no badges.

A square on the index, a step's number and its dot on the score arc are coloured by the step's least good measure:
optimal (every measure within optimal), within acceptable (a lighter blue with a flat line: it passed), over budget,
or failed. A step the run never reached is blank, as is one that passed with nothing over budget and a measure the run
did not record. The regression ring compares scores, so a square can be ringed without changing colour.

## Reading a page

The index is one table: a block of rows per journey in the overall flow's order, a row per platform in it (Linux x64,
macOS arm64, Windows x64), and a column per run: this run's first, then the latest release's run, of the version npm's
`latest` points at, so the two compare side by side, then up to ten earlier runs, newest first. A cell is
the platform's steps in that run, a square each coloured as above, so the steps line up from platform to platform
and from run to run. A square links to its step's card in this run's column and to the run's page in the others.
Earlier runs are judged with this run's budgets, so a column reads alike whenever its run was, and a square that
scores less than the same step on the same platform in the latest release's run is ringed: a regression against what
people have installed, not against last night. With no run of the latest release, nothing is ringed, and the key says
so. Earlier runs show each step as a
narrow bar without its icon, and a regression as a mark under the bar, so ten runs fit beside this one; the journey,
platform and this run's columns stay put while the earlier runs scroll. A run with no record of a journey on
a platform shows its steps there blank, as it does a step the run never reached. A journey is listed by its short
name, with its title in the tooltip. On a journey's page, the platform switch picks whose arc, output
and scores show; the measures table under each step always has every platform, with the picked one marked. A step's
card puts its input beside Rerail's output, then what was expected beside what happened. Hooks that said nothing are
named as silence: right where nothing breaks a rule, a failure where a steer was expected. The switch is CSS alone, so a
page read from the downloaded artifact needs no script.

## Informational only

Nothing here fails a job or touches the pass that gates promotion. A screenshot, redaction or write that fails is only
warned about, never failing the step or hiding why it failed, and the `summary` job's build runs even after an earlier
step failed and continues on error. Where set-up is a reviewed step (first-day, team, update-and-leave's set-up again), a set-up that fails is recorded on
the step it failed in. Where it is not, a set-up that fails leaves the journey with no data, and the run summary says
so. Every platform's response times are judged against the same budgets, though they move with the runner's load. The
run summary lists each step that needs attention on Linux x64 (`REFERENCE_PLATFORM`), and each reviewed journey with no
Linux x64 data, so it never reads clean without it.

The history comes from main's canary runs (`release-canary.yml`, nightly and by hand). Each run's `summary` job uploads
its review data as the artifact `journeys-review-data` (`build.ts --data`: which run it is, and its records without
screenshots or output, kept 90 days), and downloads the data of main's latest canary runs before it builds the pages
(`--history`).
The latest release's run (`--release`) is the newest run of `release.yml` on that version's tag, or of `journeys.yml`
dispatched by hand, whose review data is of that core version; release runs from before the review data existed
(0.2.6 and earlier) have none.
Listing those runs needs `actions: read`, which every caller of `journeys.yml` grants. A run whose data is gone, or a
download that fails, only leaves that run out.

The nightly canary run (`release-canary.yml`) links the review from its tracking issue: `journeys.yml` gives the
uploaded artifact's address and the summary's head line as its `review-url` and `review-headline` outputs, and each
text the issue gets has `[Journey review](…): <head line>.` under its counts. A night whose canary failed to publish
has no review, and no link.

## Which journeys are reviewed

The flows (`manifest.ts`'s `suite: "flow"`, which the coverage check holds equal to `steps.ts`'s list), in the order a
person meets them, which is the index page's: first-day, own-rules, agent-skills, packs, team, working-day and
update-and-leave. Each records its happy path only; a regression case of an issue is not a step, and is tested outside
the journeys. A flow that runs a step for several coding agents or several starts records one of them (Claude Code,
the update from today's `latest`); the others run the same step unrecorded. agent-skills is the agent tier's: a real Claude Code, so a step's response time is the
whole task the person waits for, on Linux only, where the agent job blanks the provider keys in its data before the
upload. Its interactions are what the skill asks for today: a skill that asks one more question shows over budget.

Two session starts are measured with the daemon's start in them, against the hook's budget, since the person waits
for it: working-day's `morning-start`, the first after the daemon stopped, and update-and-leave's `updated-session`,
which replaces the old release's daemon.

A journey that retries an attempt (agent-skills, whose Claude Code runs can fail for reasons outside Rerail) calls
`review.forget(ids)` as each attempt starts, so the page shows the last attempt's steps alone, not an earlier
attempt's later steps beside a retry that failed sooner.

Not reviewed: the checks, which no person walks as a flow. api-routes (the daemon's routes called one by one),
registry-faults (npm made slow or failing), real-agents (one steer per coding agent, a transport check),
pack-recommendations (set-up's packs for Python, ESLint and a repository with no pack), and the generated `commands`
and `published-packs` checks (one case per command and per pack).

The history of a step is kept by its journey and step id. A renamed journey or step starts its history again from the
first run that recorded the new id; earlier runs keep their records under the old one, which the index does not show.

The index page names the release candidate the records are of: the version tag that published it (`v0.2.6`), or, for a
build of main no tag published, a canary build (`0.2.6-canary.3`) or a local build (`0.2.6-main.g74e8119`), the tag of
the release expected to publish what main holds (`v0.2.6`), with the build's version beside it.

## Adding a step, or a journey

1. Add the step to the journey's file in `steps/`, with its budget and its `input` as the journey gives it. A new journey gets a file there and a place in
   `steps.ts`'s list.
2. In the journey, wrap what the person or agent does in `review.step("<id>", async (step) => …)`, and time it with
   `step.typed`, `step.agentCall`, `step.click`, `step.sessionEvent` or `step.acted`. Keep the checks of what the action
   did inside the step, so a failed check marks the step failed. Calls made only to check stay outside the timing.
3. A variant the review does not show (another repository kind, another coding agent) runs the same steps through a
   review made with `{ record: false }`.

A journey or step id `steps/` does not have fails the journey, so the two never drift apart.

## Redaction

Before anything is written, `redact.ts` blanks the dashboard's access token, replaces every link to the local
dashboard (which carries a one-time code or a checkout path) with `[dashboard link]`, and names the sandbox's paths
`<sandbox>`, `~` and `<repo>`, and the home folder of the computer the journeys run on `<home>`. A journey with two
machines (a teammate's, a second computer) redacts both sandboxes' tokens and paths. Screenshots are viewport shots of a page with no address bar; the sandbox is in the
temporary folder, so a path it shows names no person. `step.screenshot` takes a `mask` for an element that shows
anything else.

## Running

`RERAIL_JOURNEY_REVIEW_DIR=<folder> npm run journeys -- …` writes `<journey>.<platform>.json` there; without it nothing
is written. Then:

```bash
node --import tsx journeys/review/build.ts --in <folder> --out <pages folder>
```

`npm run test:journeys:unit` runs `journeys/review.test.ts`.
