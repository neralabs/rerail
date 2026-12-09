# Journey review

A page per reviewed journey, for design and product: each step a person or coding agent takes, how long the product
took to answer, how many interactions it needed, and how both compare with the step's performance budget. The pages
come out of every journeys run, as the workflow artifact `journeys-review`.

Terms:

- **Step**: one action a person or coding agent takes in a journey, and the product's answer to it. Not a vitest
  `it()`: one `it()` holds several steps, and most of its calls are checks no person makes.
- **Response time** (latency): from the action to the product's answer, measured where the product answers: a
  command's start to its exit, a hook's spawn to its answer (for a coding agent's tool call, the hooks before and after
  the call, not the turn's prompt or end), a dashboard link opened until the view is drawn.
- **Interactions**: commands typed, set-up questions answered, dashboard clicks, the coding agent's tool calls.
- **Performance budget**: per step, an **optimal** and an **acceptable** threshold for each measure (`steps.ts`).
- **Derived score**: the step's place on the emotion arc, from −2 to +2, computed from the budgets and the step's
  checks. It is not a person's feeling; a person may set it instead, and the page says so.

## What is derived, captured and authored

| On the page | Where it comes from |
| --- | --- |
| Who, goal, the mistake; each step's title, where, what was done, what was expected | Authored in `steps.ts` |
| Budgets | Authored in `steps.ts`; design and product own the values |
| Response time, interactions, where a steer came | Captured by `recorder.ts` during the run |
| Exact product text | Captured, then redacted |
| Dashboard screenshots and their pins | Captured with Playwright: a viewport shot, each pin beside the element the step names |
| Score and feeling | Derived (`compare.ts`); a person's score in `steps.ts` replaces it |
| The fix | Authored in `steps.ts`; a step that needs one and has none says so |
| What hurts most, what would make it happy | The five lowest-scored steps, then the furthest over budget; their fixes |

The derived score: −2 when the step's checks failed or it runs into an open known bug; −1 when a measure is over
budget; 0 when a measure is only within acceptable, was not measured, or the step never ran; +1 when every measure is
within optimal. +2 only from a person.

## Informational only

Nothing here fails a job or touches the pass that gates promotion. A screenshot, redaction or write that fails is only
warned about, never failing the step or hiding why it failed, and the `summary` job's build runs even after an earlier
step failed and continues on error. In fresh-install, whose set-up is a reviewed step, a set-up that fails is recorded
on the step it failed in. The other three journeys' set-up is not one of their steps, so when it fails the journey has
no data, and the run summary says so. Response times move with the runner's load, so they
are compared with the budgets on Linux x64 only (`REFERENCE_PLATFORM`); the other platforms' times show beside them.
Interactions and steers are compared everywhere. The run summary lists each step that needs attention on Linux x64, and
each reviewed journey with no Linux x64 data, so it never reads clean without it.

The nightly run (`journeys-nightly.yml`) links the review from its tracking issue: `journeys.yml` gives the uploaded
artifact's address and the summary's head line as its `review-url` and `review-headline` outputs, and each text the
issue gets has `[Journey review](…): <head line>.` under its counts. A night whose build failed has no review, and no
link.

## Adding a step, or a journey

1. Add the step to the journey's entry in `steps.ts`, with its budget.
2. In the journey, wrap what the person or agent does in `review.step("<id>", async (step) => …)`, and time it with
   `step.typed`, `step.agentCall`, `step.click`, `step.sessionEvent` or `step.acted`. Keep the checks of what the action
   did inside the step, so a failed check marks the step failed. Calls made only to check stay outside the timing.
3. A variant the review does not show (another repository kind, another coding agent) runs the same steps through a
   review made with `{ record: false }`.

A journey or step id `steps.ts` does not have fails the journey, so the two never drift apart.

## Redaction

Before anything is written, `redact.ts` blanks the dashboard's access token, replaces every link to the local
dashboard (which carries a one-time code or a checkout path) with `[dashboard link]`, and names the sandbox's paths
`<sandbox>`, `~` and `<repo>`. Screenshots are viewport shots of a page with no address bar; the sandbox is in the
temporary folder, so a path it shows names no person. `step.screenshot` takes a `mask` for an element that shows
anything else.

## Running

`RERAIL_JOURNEY_REVIEW_DIR=<folder> npm run journeys -- …` writes `<journey>.<platform>.json` there; without it nothing
is written. Then:

```bash
node --import tsx journeys/review/build.ts --in <folder> --out <pages folder>
```

`npm run test:journeys:unit` runs `journeys/review.test.ts`.
