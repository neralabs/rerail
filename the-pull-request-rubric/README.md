# Rerail pull request rubric

The draft rubric of the pull request from the branch `JeanFrancoisGagne/the-pull-request-rubric`, for the maintainers' review. The illustrated page is [index.html](index.html) in this folder. Below is the readable page, [docs/pull-request-rubric/README.md](https://github.com/neralabs/rerail/blob/JeanFrancoisGagne/the-pull-request-rubric/docs/pull-request-rubric/README.md) on that branch, as committed.

Version 0.1.0 (draft). A pull request a maintainer can decide on from its own page: one purpose that was agreed where CONTRIBUTING.md asks for it, proof anyone can rerun, a description that leads with the decision, a head that is current with main, text a reader outside the author's session understands, and an author who answers review in the same pull request. The rubric states what CONTRIBUTING.md and REVIEW.md already require and adds what the maintainers' reviews of agent-built pull requests asked for most often. It replaces neither file: where they say more, they stand.

**Who it is for.** A Rerail maintainer with ten minutes, who must decide from the pull request's page whether the change is worth their review now, what it asks them to decide, and whether its proof holds. And the coding agent that builds the pull request, which checks its own work against each line here before it asks for that time.

## How to use it

- **An author, person or agent,** checks the pull request against every line before marking it ready, and says in the description what could not pass (`runs.5`).
- **A reviewer** answers each line with pass, fail or not applicable, and quotes the line of the page, the diff or a run that decides it.
- **Mechanical** lines (13 of 53) are decided by a command, by CI or by GitHub's own state. **Judged** lines (40) are decided by reading.
- A criterion scores its passes over its applicable lines. The pull request's score is the mean of its criteria. Ready for a maintainer is 1.0.

## One purpose, agreed before the code

A maintainer reviews one thing at a time. The pull request does one thing that somebody asked for, and it is the smallest whole unit that does it. Work nobody agreed to may be closed however good it is (CONTRIBUTING.md, "Start with an issue").

### The work was asked for

| Id | The pull request passes when | Decided | Notes |
| --- | --- | --- | --- |
| `agreed.1` | The description's first lines link the issue the pull request resolves (`Fixes #n`), or the change is one CONTRIBUTING.md lets go straight to a pull request. | judged |  |
| `agreed.2` | A change to how Rerail behaves, to a format, to the API or to what a pack publishes was agreed with a maintainer in its issue before the code was written. | judged | may be n/a |
| `agreed.3` | The issue is assigned to the author, so nobody else builds the same thing. | mechanical | may be n/a |

<details><summary>How each line is decided</summary>

- `agreed.1`: Pass when a closing link to an issue of this repository is present, or the change is a typo or documentation fix, a bug fix with a test that fails without it, or a rule's false positive or negative with the triggering code as a test. Fail otherwise.
- `agreed.2`: Pass when the linked issue shows a maintainer agreeing to the approach before the branch's first commit. n/a for the changes that need no issue. Fail when the agreement is missing, or comes after the code.
- `agreed.3`: Pass when the linked issue's assignees include the pull request's author. n/a when no issue is needed. Read the issue's state, not the description.

</details>

### One purpose, one whole unit

| Id | The pull request passes when | Decided | Notes |
| --- | --- | --- | --- |
| `one_purpose.1` | The purpose can be said in one sentence with no "and", and every change in the diff serves it. | judged |  |
| `one_purpose.2` | A bug fix carries only what stops the bug. What else the author found is another pull request. | judged | may be n/a; for bug fix |
| `one_purpose.3` | Refactoring and behaviour changes are in separate pull requests. | judged |  |
| `one_purpose.4` | It is a whole unit: a reviewer can review it, test it, merge it and revert it alone. It was not cut from a larger change only to be smaller. | judged |  |
| `one_purpose.5` | It does not stand on another open pull request, or it says which one and why it cannot wait for it to merge. | judged |  |

<details><summary>How each line is decided</summary>

- `one_purpose.1`: Write the purpose from the title. Fail when the diff holds a change that sentence does not cover, or when the title needs two clauses for two outcomes.
- `one_purpose.2`: For a bug fix, fail when the diff also moves, renames, cleans up or adds behaviour the issue does not ask for. n/a for other kinds.
- `one_purpose.3`: Fail when one diff both restructures code and changes what a person or a caller gets. A move a fix cannot be made without passes when the description says so.
- `one_purpose.4`: Fail when the description says another pull request must land for this one to be useful or testable, or when the diff adds an interface that only a later pull request uses. Size alone never fails this.
- `one_purpose.5`: Pass when its base is main and its commits hold no other open pull request's commits, or when "How it fits" names the pull request it stands on and the reason.

</details>

## Proof a reviewer can rerun

The maintainers praised evidence and corrected everything around it: tests that prove less than they say, an operating system never run, the worst case not measured, and sentences stronger than the runs behind them. Each line here is one of those corrections.

### Tests that can fail

| Id | The pull request passes when | Decided | Notes |
| --- | --- | --- | --- |
| `tests.1` | A test fails without the change and passes with it, and the description names it. | judged | may be n/a; for bug fix, feature, pack |
| `tests.2` | Each new case checks the behaviour through the code that runs in the product, and fails when the line it guards is removed. | judged | may be n/a; check the substance |
| `tests.3` | A change to what the engine parses, resolves or reports has a Rust test in `native/` that fails without it. | judged | may be n/a |
| `tests.4` | Each changed test file ran 30 times in a row with no failure on every operating system CI runs it on, beside the test files that share its CI shard. | judged | may be n/a |

<details><summary>How each line is decided</summary>

- `tests.1`: Find the named test in the diff and read what it asserts. Fail when no test is named, or the named test would pass on main. n/a for documentation only.
- `tests.2`: Fail for a case that asserts on a message's text where the behaviour could be run, on a stand-in never shown to behave like the real thing, or on a value that cannot differ. Reward the check, not the count of cases.
- `tests.3`: n/a when the diff touches nothing under `native/`. Otherwise find the Rust test.
- `tests.4`: Pass when "How you tested it" gives, per changed test file and per operating system, the count of runs and of failures, and each is 30 of 30. n/a when no test file changed.

</details>

### Runs with their counts

| Id | The pull request passes when | Decided | Notes |
| --- | --- | --- | --- |
| `runs.1` | `npm run check` and `npm test` pass at the head, with `npm run build` run first. | mechanical |  |
| `runs.2` | The change ran on Linux and on Windows. It ran on macOS too, or the description says it did not. | judged |  |
| `runs.3` | A claim about speed, memory or load rests on a measurement with its method: what ran, on what kind of machine, how many times, with main and the change measured in the same job. | judged | may be n/a |
| `runs.4` | The worst realistic case was measured or named: the largest repository, list or file the change will meet in use. | judged | may be n/a |
| `runs.5` | The description lists what was not run and what is not known. | judged |  |

<details><summary>How each line is decided</summary>

- `runs.1`: Read the result of the required check `CI result` at the head commit. Pass only when it succeeded at that commit.
- `runs.2`: Pass when "How you tested it" names each operating system with what ran there, and says in words when macOS was not run. Fail when an operating system the change can behave differently on is neither run nor named.
- `runs.3`: n/a when the pull request makes no such claim. Fail when a figure has no method, when the two sides ran on different machines or at different times, or when one run stands for a rate.
- `runs.4`: n/a when the change's cost does not grow with any input. Otherwise pass when the description says which input is the worst a person would have and what the change does there, by a run or by stated reasoning.
- `runs.5`: Pass when a part named for it exists and is specific. A pull request that claims nothing was left out passes only when the proof above covers every claim.

</details>

### Sentences no stronger than the runs

| Id | The pull request passes when | Decided | Notes |
| --- | --- | --- | --- |
| `claims.1` | No sentence in the description, the release note or a code comment claims more than a run shows. | judged | check the substance |
| `claims.2` | Every figure names the run it came from and the size it was measured at. | judged | may be n/a |

<details><summary>How each line is decided</summary>

- `claims.1`: Read each "always", "never", "every", "no longer" and "cannot". Fail when a case the proof does not cover would make the sentence false.
- `claims.2`: Fail when a number appears with no run, or is quoted for one size and was measured at another. n/a when the description holds no figure.

</details>

## A description a maintainer can decide from

A maintainer closed a set of pull requests because none said how it fits with the others or whether it is worth landing: "that sorting belongs to the author, before review". The description answers those two questions first, inside the repository's own template.

### What a reader meets first

| Id | The pull request passes when | Decided | Notes |
| --- | --- | --- | --- |
| `opening.1` | It keeps the repository's template: the issue line, "What and why", "How you tested it" and the checklist. | mechanical |  |
| `opening.2` | It opens with the one decision it asks of the reviewer and the author's recommendation. | judged |  |
| `opening.3` | A table gives, for each change: what the code was meant to do and where that is written, what was found and by which run, and what the pull request does now. | judged |  |
| `opening.4` | "How it fits" says whether it stands alone, what it needs, what needs it, and which open work it overlaps. | judged |  |
| `opening.5` | "Why it is worth landing" says who meets the problem, how often, with evidence, and what not landing costs. | judged |  |

<details><summary>How each line is decided</summary>

- `opening.1`: Pass when the four parts are present under their own names. Added parts do not fail it.
- `opening.2`: Pass when the first screen holds one question a maintainer can answer yes or no, and what the author recommends. Fail for a summary with no decision.
- `opening.3`: Pass when the table sits in the first screen, has a row per change, and each cell is true and clear read alone. A reader who stops after it must know what changes.
- `opening.4`: Pass when all four are answered, "nothing" included where true. Fail when a reviewer would have to work out its place among other pull requests.
- `opening.5`: Fail when the worth is stated for the code ("cleaner", "more robust") and not for a person who uses Rerail or works on it.

</details>

### What a reader can check

| Id | The pull request passes when | Decided | Notes |
| --- | --- | --- | --- |
| `body.1` | It shows where the change lands: the files or modules, and what each does in the change. | judged |  |
| `body.2` | Each decision that matters is shown with the options considered, what each costs, the evidence, and what would change the choice. | judged | may be n/a |
| `body.3` | The rule-file format, the API and installed packs keep working, or it says what changes and how people upgrade. | judged |  |
| `body.4` | Each question left for a maintainer is one only a maintainer can answer. What the code and the release history settle, the author decided and wrote down here. | judged |  |
| `body.5` | The part in view reads in five minutes: about 1,000 words. Longer evidence is folded. | mechanical |  |

<details><summary>How each line is decided</summary>

- `body.1`: Pass for a short map a reviewer can follow into the diff. Fail when the diff's files are more than the map names.
- `body.2`: n/a when the change makes no choice between ways. Fail when an option a reviewer would ask about is missing, or the chosen way is only asserted.
- `body.3`: Pass when the description states compatibility in words, and the diff bears it out.
- `body.4`: Fail when the description asks a question its own diff, the tags or the documents answer. Fail when a product ruling is taken silently.
- `body.5`: Count the words outside folded sections. Pass at 1,200 or fewer.

</details>

## Current with main and with other open work

In the maintainers' reviews of agent-built pull requests, each one that ended in "changes requested" had met a head that had fallen behind main. A pull request is read against the main of the day it is read.

### Nothing stale

| Id | The pull request passes when | Decided | Notes |
| --- | --- | --- | --- |
| `with_main.1` | Its head merges with today's main with no merge conflict. | mechanical |  |
| `with_main.2` | Where main changed a file this change also changes, both sides were read, and the description says what each does there and that both hold. | judged | may be n/a |
| `with_main.3` | It names every open pull request that changes a file it changes, and says how the two merge. | mechanical | may be n/a |
| `with_main.4` | No sentence describes main as it was. What the description, the comments and the release note say of main is true at the head. | judged |  |
| `with_main.5` | It uses no design an accepted decision record rules out, and cites the records it read where it touches their subject. | judged | may be n/a |

<details><summary>How each line is decided</summary>

- `with_main.1`: Read GitHub's merge state for the pull request. Pass when it reports no merge conflict.
- `with_main.2`: List the files changed on both sides since the branch last took main. n/a when there are none. Fail when one is not named in the description.
- `with_main.3`: Compare the diff's files with the files of every open pull request. Fail for one the description leaves out. n/a when none shares a file.
- `with_main.4`: Check each statement about main's behaviour, a line number or another pull request's state against the head. Fail for one that a later merge made false.
- `with_main.5`: n/a when no decision record covers the area. Fail when the change repeats an approach a record or a maintainer's earlier ruling declined.

</details>

## Text for a reader outside the author's session

Everything here is public the moment it is pushed, and a squash-merged message cannot be changed afterwards. A maintainer reads it with none of the context an agent's session held.

### Public, plain and current

| Id | The pull request passes when | Decided | Notes |
| --- | --- | --- | --- |
| `plain_text.1` | The title says what a person gets, as `Area: outcome`, with no ticket id. | judged |  |
| `plain_text.2` | The description, commit messages, comments, fixtures and any attached trace hold only approved Rerail context (CONTRIBUTING.md, "Keeping private context out"). | judged | one hit fails it |
| `plain_text.3` | No word needs the author's working session to be understood: no task or agent names, no round or candidate numbers, no machine names. | judged |  |
| `plain_text.4` | Every commit message, merge commits included, is a plain sentence about the change. | judged |  |
| `plain_text.5` | The release note says what changed for the person upgrading, in at most 60 words, with no hash, ticket or pull request number. | mechanical | may be n/a |
| `plain_text.6` | Documents that described the old behaviour are updated in this pull request. | judged |  |
| `plain_text.7` | Words Rerail defines in CONTEXT.md are used as defined there. | judged |  |

<details><summary>How each line is decided</summary>

- `plain_text.1`: Pass when the title names an area of Rerail and an outcome a person could observe. Fail for a title that names the mechanism only.
- `plain_text.2`: Search them for private project names, customer names, internal ticket ids and URLs, personal paths and usernames. One hit fails it. `npm run check:internal-refs` covers tracked files only: read the rest.
- `plain_text.3`: Read as someone who saw nothing but this page. Fail for a term defined nowhere in the repository or the page.
- `plain_text.4`: Read every commit the pull request adds. Fail for a machine name, a personal path, a working nickname for the branch, or a message that says nothing ("fix", "wip").
- `plain_text.5`: n/a when the change needs no changeset or changelog entry. Otherwise read CI's release-note check at the head.
- `plain_text.6`: Search `README.md` and `docs/` for the behaviour the change replaces. Fail when a page still describes it.
- `plain_text.7`: Fail when the page uses Rule, Violation, Audit, Rule Mode or another defined term for something else, or invents a second name for one.

</details>

## Conduct while it is under review

A pull request is a conversation the author keeps short. The maintainers asked for drafts opened early, follow-ups closed where they were raised, and a branch that holds still while someone reads it.

### One conversation, in one place

| Id | The pull request passes when | Decided | Notes |
| --- | --- | --- | --- |
| `conduct.1` | It opened as a draft and was marked ready only once CI passed at its head. | mechanical |  |
| `conduct.2` | Every finding of the automated reviewer is closed in this pull request before a maintainer is asked to read it, nits included. | judged |  |
| `conduct.3` | A follow-up a reviewer names is resolved in this pull request while it is open, not in a second one. | judged | may be n/a |
| `conduct.4` | A maintainer's review is answered before the author starts other work: in words, and with commits that each name the point they answer. | judged | may be n/a |
| `conduct.5` | The branch is never force-pushed, and takes no commit between a review and the author's answer to it other than that answer. | mechanical | one hit fails it |
| `conduct.6` | Once a maintainer pushes to the branch or says they will finish it, the author pushes nothing more to it. | mechanical | may be n/a |
| `conduct.7` | A pull request or an issue the team closed is not reopened or sent again without a maintainer's word. | judged |  |
| `conduct.8` | The author has at most five pull requests open that wait on a maintainer. | mechanical |  |

<details><summary>How each line is decided</summary>

- `conduct.1`: Read the pull request's events. Pass when the ready mark comes after a passing run of the required check at the same head.
- `conduct.2`: Pass when the reviewer's newest review at the head lists no blocker, follow-up or nit, or each one is answered by a commit the author's reply names.
- `conduct.3`: Fail when a point a reviewer raised here is answered by "in a later pull request" without that reviewer's agreement.
- `conduct.4`: n/a before the first review by a person. Pass when every point has a reply that says what was done and in which commit, or why not.
- `conduct.5`: Read the pull request's events for a forced push. One fails it.
- `conduct.6`: n/a when no maintainer has pushed or said so. Fail for an author's commit after it.
- `conduct.7`: Search closed pull requests and issues for the same change. Fail when this one repeats a closed one and links no maintainer's agreement.
- `conduct.8`: Count the author's open pull requests that are ready for review and that the automated reviewer cannot approve alone. Pass at five or fewer, this one included.

</details>

## The repository's own floor

CONTRIBUTING.md and REVIEW.md are the floor, and this rubric does not restate them line by line. These four predicates check that the floor was met.

### CONTRIBUTING.md and REVIEW.md

| Id | The pull request passes when | Decided | Notes |
| --- | --- | --- | --- |
| `repository_floor.1` | Every box of the template's checklist is ticked, and each tick is true. | judged | one hit fails it |
| `repository_floor.2` | Nothing under "What blocks a merge here" in REVIEW.md applies to the diff. | judged | one hit fails it |
| `repository_floor.3` | The required check `CI result` passed at the head commit. | mechanical |  |
| `repository_floor.4` | A change on a high-risk path of REVIEW.md says so in the description, and asks for a person's review. | mechanical | may be n/a |

<details><summary>How each line is decided</summary>

- `repository_floor.1`: Check each ticked box against the diff: the licence check, the tests, the documents, the changeset or changelog entry, the npm page. An untrue tick fails it.
- `repository_floor.2`: Read the diff against each blocker: third-party material without provenance, pack data tracked or missing, hand edits to generated files, language branching outside an Engine Adapter, misplaced rule documents, engine behaviour without a Rust test, unrecorded grammar changes, unevaluated rules shipped.
- `repository_floor.3`: Read the check's conclusion at the head. A red job that is not the change's own is still a fail until it passes: say which job and why it is not the change's.
- `repository_floor.4`: Compare the diff's paths with REVIEW.md's `highRiskPaths`. n/a when none matches. Fail when one matches and the description does not name it.

</details>

## Questions for the maintainers

| | About | Question | Proposed |
| --- | --- | --- | --- |
| Q1 | `thresholds.item_accept` | Is "ready for a maintainer" every applicable predicate passing (1.0), or a lower bar with a named set that must pass? | 1.0. A predicate that cannot pass is said in the description (runs.5), so a maintainer never finds the gap first. |
| Q2 | `tests.4` | Is 30 runs in a row per changed test file, per operating system, the right count for an agent-built pull request? | Keep 30 for agents, who can afford it. It has caught every flaky case we shipped before a maintainer did. |
| Q3 | `conduct.8` | How many pull requests may one author have waiting on a maintainer at once? | Five. The number is yours to set; the rubric needs one. |
| Q4 | `runs.2` | Must an agent run macOS itself, or is saying it did not enough? | Saying so is enough today. Agents here have no macOS machine, and a maintainer runs it. |
| Q5 | `placement` | Where does the rubric live, and what does CONTRIBUTING.md say of it? | The spec and its rendered page under docs/, with one paragraph in CONTRIBUTING.md, "Before you open a pull request", that sends coding agents to it. |
| Q6 | `scoring` | Should the automated reviewer score each pull request against it and post the failed predicates? | Yes, as a comment and not as a blocker at first. The mechanical predicates need no judge and can run in CI. |

## Where each lens comes from

- **One purpose, agreed before the code:** CONTRIBUTING.md, "Start with an issue", "Large changes"; A maintainer's review: a whole feature is the unit, and size is a signal, never a limit; A maintainer's review: a bug fix carries only what stops the bug.
- **Proof a reviewer can rerun:** CONTRIBUTING.md, "Before you open a pull request"; REVIEW.md, "Engine behaviour without a Rust test"; The maintainers' reviews of eleven pull requests: tests that prove less than they say, macOS not run, the worst case not measured, sentences stronger than the evidence.
- **A description a maintainer can decide from:** .github/pull_request_template.md; A maintainer's closing note: how it fits with the others and whether it is worth landing belong to the author, before review; A maintainer on the intent table: at a glance it gives the pull request's delta.
- **Current with main and with other open work:** The maintainers' reviews: every 'changes requested' met a head behind main; A maintainer's review: a design a decision record had ruled out.
- **Text for a reader outside the author's session:** CONTRIBUTING.md, "Keeping private context out"; REVIEW.md, "What rerail is" (terms as CONTEXT.md defines them); The maintainers' feedback: write for a reader outside the author's session.
- **Conduct while it is under review:** CONTRIBUTING.md, "Contribution flow", "AI tools and automated accounts"; A maintainer's request: resolve follow-ups in the pull request that drew them, while it is a draft; A maintainer's request: open early as a draft, so the team can look and contribute.
- **The repository's own floor:** CONTRIBUTING.md, "Before you open a pull request"; REVIEW.md, "What blocks a merge here", "High-risk areas".
