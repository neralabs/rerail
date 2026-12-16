# Rerail benchmark report

The changes this report measures are in the draft pull requests [#1713](https://github.com/neralabs/rerail/pull/1713), [#1714](https://github.com/neralabs/rerail/pull/1714), [#1715](https://github.com/neralabs/rerail/pull/1715), [#1716](https://github.com/neralabs/rerail/pull/1716), [#1717](https://github.com/neralabs/rerail/pull/1717) and [#1718](https://github.com/neralabs/rerail/pull/1718), and in [#1641](https://github.com/neralabs/rerail/pull/1641). The same report as one page with its charts: [report.html](report.html) (download it and open it in a browser).

*1 to 15 December 2026. From Nera, 16 December 2026. Every figure was read by 15 December 2026, 10:29 Eastern time.*

Rerail watches the edits a coding agent such as Claude Code or Codex makes, and checks each one against the rules a project has turned on. When an edit breaks a rule, Rerail steers the agent: it sends the agent a short note that names the rule, so the agent can fix the break before its next step.

Rerail hears about the agent's work through hooks. A hook is a small program the agent runs before and after each tool call (a file edit, a shell command, a file read) and at the end of each turn, when the agent hands control back to the person. The agent waits for each hook to finish. Behind the hooks, a background service called the daemon does Rerail's work: it tracks the project's files and runs the checks. This report measures what a user feels of all this: the wait after each edit, the wait at the end of a turn, and the memory and processor time the daemon takes from the computer.

> **The answer in short.**
>
> Our changes cut those waits many times over in the runs we made, most of them on Linux. With eight agent sessions (separate conversations with an agent) working at once, the median wait at the end of a turn fell from 15,272 ms to 477 ms with #1718; the median is the middle value, so half the turns waited less. With a change in #1715, the 95th percentile of hook waits fell from 3,441 ms to 109 ms; that is the wait 95 of 100 hooks stay under, the slow tail a user notices. The same group cut the share of the daemon's busy time spent re-reading rule files from about half to between 2 and 6 percent. On Windows, the median hook wait in a fresh session fell from 250.3 ms to 115.0 ms with the start-up fixes measured together, #1641 among them (#1716). In our load test we plant 21 edits that break a rule on purpose; there a change in #1718 cut the planted breaks that never got a steer from 5 and 6 of 21 (Claude Code and Codex) to 0.
>
> None of this has reached a released Rerail, and real use is still slow. Most of the gains were read on Linux. Our Windows load test failed on 14 December and has not run again with the changes. In that run no planted break got its steer in the reply to its own edit, under either agent. A Windows laptop on our latest build, which carries our patches, still had a typical working hour with a median hook wait of 2,184 ms on 12 to 15 December, against our target of 300 ms. Rerail meets none of the 8 criteria we set for daily use, under any of the three agents we test.

| Figure | What it counts |
| --- | --- |
| 71 | of our pull requests merged into Rerail from 1 to 15 December (UTC days). One more, #1641, is open and waits for its code owner. |
| 105 | before-and-after figures in this report, from 39 changes. 74 measure changes on branches, now grouped into six pull requests; 20 come from #1641 and our merged pull requests; 11 measure our combined builds. |
| 1 of 11 | load test runs met the conditions for a fair verdict. That run, on 14 December, failed under both agents; 6 ran without those conditions, 4 gave no figures. |
| 1 of 20 | sets of our benchmark plan have run: only the nightly Windows load test. |
| 2,184 ms | the typical working hour's median hook wait on the laptop on build 30. Before the 7 December reboot it was 2,215 ms; after it, 648 ms. Our target is 300 ms. |
| 0 of 8 | criteria met under each of Claude Code, Codex and Antigravity on 15 December. On 3 December: 0 of 7, Claude Code only. |

The sections build on each other. Sections 1 and 2 explain how Rerail works and how we measure a wait. Sections 3 to 7 show where Rerail stands: on a working laptop, under a scripted load, against our benchmark plan and against our criteria. Sections 8 to 16 show what the changes do, one section per pull request. Sections 17 and 18 list what is still open and how to review a change with these figures.

Contents:

- [1. What Rerail does when an agent edits a file](#1-what-rerail-does-when-an-agent-edits-a-file)
- [2. How we turn many waits into a few numbers](#2-how-we-turn-many-waits-into-a-few-numbers)
- [3. How slow is Rerail on a working laptop?](#3-how-slow-is-rerail-on-a-working-laptop)
- [4. The two weeks on one line](#4-the-two-weeks-on-one-line)
- [5. Does Rerail keep up under a heavy load?](#5-does-rerail-keep-up-under-a-heavy-load)
- [6. How much of our benchmark plan has run?](#6-how-much-of-our-benchmark-plan-has-run)
- [7. How far is Rerail from our criteria?](#7-how-far-is-rerail-from-our-criteria)
- [8. What the changes do: all 105 figures](#8-what-the-changes-do-all-105-figures)
- [9. Hooks: a hook answers before the daemon finishes loading](#9-hooks-a-hook-answers-before-the-daemon-finishes-loading)
- [10. Turn end: every check runs and its findings reach the agent](#10-turn-end-every-check-runs-and-its-findings-reach-the-agent)
- [11. Catalog and sessions: read only what changed](#11-catalog-and-sessions-read-only-what-changed)
- [12. Rule engine: prepare rule packs off the edit's path](#12-rule-engine-prepare-rule-packs-off-the-edits-path)
- [13. Storage: Rerail's own files survive damage and keep no secrets](#13-storage-rerails-own-files-survive-damage-and-keep-no-secrets)
- [14. Git: Git's answers and Windows paths agree with Git](#14-git-gits-answers-and-windows-paths-agree-with-git)
- [15. Changes already merged](#15-changes-already-merged)
- [16. Combined builds 29 and 30](#16-laptop-builds-29-and-30)
- [17. What is still open](#17-what-is-still-open)
- [18. How to review a change with this report](#18-how-to-review-a-change-with-this-report)
- [19. Sources and conventions](#19-sources-and-conventions)
- [Every laptop hour](#appendix-a-every-laptop-hour)
- [Every laptop event](#appendix-b-every-laptop-event)
- [Our merged pull requests](#appendix-c-our-merged-pull-requests)
- [Every load run and empty night](#appendix-d-every-load-run-and-empty-night)

## 1. What Rerail does when an agent edits a file

*What happens between an agent's edit and its next step?*

An agent works in sessions. A session is one conversation with the agent in one project folder, and several sessions can run at once on the same computer. Inside a session the agent works in turns: it reads the person's request, makes tool calls, and hands control back at the turn's end.

Each tool call passes through Rerail in five steps:

1. Before the call, the agent runs Rerail's PreToolUse hook. The hook sends the event to the daemon and waits for its answer, and the agent waits with it.
2. The tool runs: for example, it writes a file.
3. After the call, the agent runs the PostToolUse hook. The daemon records the edit and queues a check: a run of every rule that applies to the edited file. If the check ends before the hook answers, any finding (a rule break the check found) comes back to the agent inside this answer. This report calls that a steer in the edit's own answer. It is the best case: the agent learns of the break before its next step.
4. If the check ends later, Rerail holds the finding and delivers it with a later answer: the next tool call's hook, or the hook at the turn's end.
5. At the end of the turn the agent runs the Stop hook. Rerail waits there for checks still running, so it can deliver their findings before the person takes over. A user feels this as the pause before the agent's last message.

> **Diagram, in words.** The agent makes a tool call and waits. Rerail's hook sends the event to the daemon. The daemon records the edit and queues a check, which the rule engine runs on the edited file. A finding comes back to the agent as a steer: in the answer to the edit itself if the check ends in time, otherwise with a later hook.

Two more hooks appear in this report: SessionStart, when a session opens, and SessionEnd, when it closes. Codex also runs UserPromptSubmit when the person sends a message, and Rerail can steer there too.

One daemon serves every session on the computer. Most of its work runs on one main thread, a single line of execution, so a slow task there delays every hook of every session. When the main thread stays busy and hooks pile up, we call it a stall.

A checkout is a copy of a repository on disk where an agent works. A worktree is an extra checkout that Git links to the same repository, so several agents can work on one repository side by side. The daemon walks each checkout's folders to find its files, and keeps a catalog per checkout: which rules apply and which files they cover. When files or worktrees change, it refreshes the catalog.

Rules come from rule packs, one per language or tool (Python, JavaScript, TypeScript, Node and others), and from rules a team writes. Each rule is set either to steer, or to Log, where Rerail records a break but does not tell the agent. The rule engine is the part of Rerail that runs checks; part of it runs inside the daemon and part in a separate native program. A check that needs only the edited file is a file-local check. It waits in a queue, with a limit of 60 seconds.

## 2. How we turn many waits into a few numbers

*A busy agent runs thousands of hooks an hour. Which figures sum them up, and what do our levels mean?*

| Term | What it means |
| --- | --- |
| Median, or p50 | The middle wait: half the waits were shorter, half longer. |
| 95th percentile, or p95 | The wait that 95 of 100 stay under. It shows the slow tail a user notices. The p90 is the same idea at 90 of 100. |
| Floor | What a hook costs when the daemon does no work: starting the hook program and getting its reply. It differs by agent. On the load-test machine on 14 December it was 117 ms under Claude Code and 392 ms under Codex. |
| Sessions | How many agent sessions work at the same time. Most figures use 1, 4 or 8. |
| Before and after | Before is Rerail's main branch on the day of the run, or our older build. After is the same code with the change, or our newer build. Both run on the same machine unless the row says otherwise. A commit id such as d2db88f95a names the exact code measured. |
| Load | A machine's load average: how many processes wanted a processor at once, averaged over a minute. A row that says 'load 10 to 13' ran on a machine busy with other work. |
| Memory | The working set, or resident memory (RSS), is the RAM the daemon holds. The heap is the part of it that JavaScript manages. MB is a million bytes and MiB is 1,048,576 bytes; each figure keeps its source's unit. |
| CPU, % of a core | Processor time the daemon used. 100% is one processor core busy the whole time. |

We set levels for a hook's wait on 26 November 2026. They are our own targets, not Rerail's:

| Level | Median | p95 |
| --- | --- | --- |
| Green | 150 ms or less | 500 ms or less |
| Amber | 300 ms or less | 1,000 ms or less |
| Red | above amber | above amber |

An hour of hooks is green when both its median and its p95 are within green, amber when both are within amber, and red otherwise.

We measured on the machines below. The report names each one by what it is:

| Machine | What we used it for |
| --- | --- |
| The laptop: Windows 11, where one of us works all day | Real use, hour by hour (section 3) |
| Windows 11 virtual machine with 8 processors, on a desktop | The load test (section 5) |
| Linux x64 server, 16 cores, shared with other work | Before-and-after runs at 1, 4 and 8 sessions, and at 20, 200 and 400 checkouts |
| Linux x64, the change author's own load script | Runs the author of a change made with a script of up to eight sessions |
| Linux test machine; Windows 11 test machine | Before-and-after runs; on Windows, often with nothing else running |
| Linux x64 with an Intel Core i5-14400; a Linux desktop | Hook start-up timings |
| Linux x64, Windows 11 x64 | Figures from a change's pull request description that name only the system |
| GitHub's CI runners | One CI figure (F91) |

## 3. How slow is Rerail on a working laptop?

*How long did one developer wait for Rerail's hooks over two weeks of real work?*

We read the time of every Rerail hook in the Claude Code transcripts of one Windows 11 laptop, where one of us works all day with many Claude Code sessions across 17 repositories that have Rerail on. The read covers 1 December 00:00 to 15 December 10:00, laptop time (Eastern, UTC-5): 346 clock hours and 683,481 hooks. Our script hours_table.py groups the hooks by clock hour; a second script gave each day's median and p95 over all its hooks. Codex left no hook records on the laptop in these two weeks, so every figure here is Claude Code's. Rerail has no reader for Antigravity's records yet.

The laptop ran our own builds of Rerail: build 28 until 12 December 20:34, then build 30. Each is Rerail's main branch with our patches added; section 16 measures them. Until 7 December the laptop also ran our own automation, hundreds of Python and shell processes that loaded the whole machine. We moved it off and rebooted the laptop on 7 December. That splits the two weeks into three phases: build 28 under heavy other load, build 28 after the reboot, and build 30.

Our monitor asks the daemon for its status at regular times; these are the status readings in the notes below. When the daemon stalled, with its main thread busy and either two status readings unanswered or an hour's median wait over 2 s (our alarm line), we restarted it by hand. We call these restarts on a busy thread. Our log names 49 of them; the true number is at least that. The daemon also ended by itself 11 times, mostly when its memory passed 4 to 7 GB, and a new one took its place.

### Every hour of the two weeks

> **Chart, in words.** Each cell is one clock hour, shaded by the hour's median hook wait: the darker, the slower. Rows are 1 to 15 December, columns the hours 00:00 to 23:00. A yellow dot marks the 19 hours that met amber; no hour met green. Red notches mark our restarts; black bars mark the 7 December reboot and the switch to build 30. The first week is dark for hours at a time. After the reboot most hours sit between 300 ms and 1 s, and build 30's working hours on 14 and 15 December turn dark again. Every hour's figures are in the table of every laptop hour at the end.

### Day by day

Each day's median and p95 below are taken over every hook of the day, pooled. The typical hour's median is the middle of the day's hourly medians, so a quiet hour counts as much as a busy one. The chart's scale is logarithmic: each grid step is about three times slower than the one below.

> **Chart, in words.** Two lines, one point per day: the median and the p95 over all of the day's hooks, against dashed lines for our green and amber levels. A grey whisker spans each day's best and worst hourly median. No day reaches amber. The median is 815 ms on 1 December and peaks at 4,478 ms on 6 December. It falls to 325 ms on 8 December and stays between 325 and 750 ms to 13 December, then rises on build 30 to 1,552 ms on 14 December and 2,872 ms on 15 December.

| Day | Build | Hooks | Median, all hooks | p95, all hooks | Typical hour's median | Best hour | Worst hour | Waits of 8 s or more | Failed | Amber hours | Restarts by us | Daemon ended by itself |
| --- | --- | ---: | ---: | ---: | ---: | --- | --- | ---: | ---: | ---: | ---: | ---: |
| 2026-12-01 | build 28 | 70,084 | 815 ms | 11,206 ms | 732 ms | 05:00, 236 ms | 01:00, 12,342 ms | 5,460 | 8 | 2 | 5 | 0 |
| 2026-12-02 | build 28 | 91,167 | 1,067 ms | 9,878 ms | 1,243 ms | 23:00, 458 ms | 00:00, 2,586 ms | 5,481 | 14 | 0 | 14 | 0 |
| 2026-12-03 | build 28 | 80,840 | 2,055 ms | 15,465 ms | 2,421 ms | 19:00, 589 ms | 13:00, 9,283 ms | 10,970 | 3 | 0 | 7 | 0 |
| 2026-12-04 | build 28 | 56,993 | 1,849 ms | 14,086 ms | 1,951 ms | 05:00, 318 ms | 09:00, 34,164 ms | 5,656 | 15 | 0 | 3 | 2 |
| 2026-12-05 | build 28 | 19,927 | 1,611 ms | 9,625 ms | 1,581 ms | 09:00, 875 ms | 07:00, 5,366 ms | 1,433 | 3 | 0 | 6 | 0 |
| 2026-12-06 | build 28 | 29,914 | 4,478 ms | 22,673 ms | 4,019 ms | 22:00, 659 ms | 20:00, 14,487 ms | 9,298 | 10 | 0 | 3 | 1 |
| 2026-12-07 | build 28 | 70,650 | 981 ms | 13,703 ms | 1,076 ms | 19:00, 239 ms | 11:00, 11,336 ms | 6,529 | 4 | 1 | 1 | 0 |
| 2026-12-08 | build 28 | 20,750 | 325 ms | 1,469 ms | 326 ms | 13:00, 196 ms | 00:00, 913 ms | 36 | 0 | 8 | 0 | 1 |
| 2026-12-09 | build 28 | 62,513 | 551 ms | 3,442 ms | 429 ms | 00:00, 227 ms | 18:00, 2,225 ms | 813 | 5 | 8 | 1 | 6 |
| 2026-12-10 | build 28 | 49,440 | 750 ms | 5,487 ms | 774 ms | 07:00, 338 ms | 14:00, 2,139 ms | 1,221 | 6 | 0 | 2 | 1 |
| 2026-12-11 | build 28 | 25,335 | 696 ms | 5,778 ms | 673 ms | 18:00, 319 ms | 15:00, 2,000 ms | 728 | 3 | 0 | 1 | 0 |
| 2026-12-12 | build 28 to 20:34, then build 30 | 42,924 | 588 ms | 3,964 ms | 561 ms | 03:00, 393 ms | 07:00, 1,644 ms | 743 | 1 | 0 | 1 | 1 |
| 2026-12-13 | build 30 | 21,552 | 702 ms | 3,589 ms | 668 ms | 00:00, 441 ms | 11:00, 19,276 ms | 59 | 3 | 0 | 0 | 0 |
| 2026-12-14 | build 30 | 32,815 | 1,552 ms | 7,852 ms | 973 ms | 16:00, 372 ms | 13:00, 4,006 ms | 1,561 | 2 | 0 | 4 | 0 |
| 2026-12-15 | build 30 | 8,577 | 2,872 ms | 11,321 ms | 1,232 ms | 01:00, 480 ms | 07:00, 5,774 ms | 1,129 | 0 | 0 | 1 | 0 |

No day met even amber. The pooled median stayed between 325 and 750 ms from 8 to 13 December, then rose on build 30 to 1,552 ms on 14 December and 2,872 ms on 15 December, the second-worst day after 6 December (4,478 ms). The slow hours were 09:00 to 14:00 on 14 December (hourly medians 2,184 to 4,006 ms) and 08:00 to 10:00 on 15 December (2,269 and 3,647 ms). What happened each day:

- **2026-12-01.** Hours 00:00 to 03:00 sat at medians of 10.0 to 12.3 s: the daemon stalled in the worktree walk, and the restart after two unanswered status readings (01:42:20, 01:47:52) did not clear it. Windows Update rebooted the laptop at 03:16; the 04:00 hour has no hook. After the reboot, 05:00 (236 ms) and 16:00 (266 ms) were the day's two amber hours. Restarts on a busy thread at about 01:50, 10:02, 13:31, 15:51 and 21:58. From 22:00 headless Edge processes of a video recording loaded the whole machine; a bare node start took 1,170 ms against 81 to 92 ms earlier.
- **2026-12-02.** Every hour red; the most hooks of any day (91,167). Our run log counts 17 stalls in the day, each a busy daemon thread, nearly all in the worktree walk (#recordWorktree: realpath, existsSync, file reads) and one in #rereadMissingTexts. 14 log entries name the restart and the new daemon's process id; entries for the 7th, 9th and 12th stalls were not found, so the restart count reads 14. One of our repositories held 316 worktrees, made by our own automation, and every refresh resolved each one; our cleanup job cut it to 186 by 12:55.
- **2026-12-03.** Every hour red; the most hooks at 8 s or more of any day (10,970). Restarts on a busy thread at 00:15, 02:48, 03:59, 06:17, 08:05, 09:02 and 12:00; the log numbers these stalls 18 to 25, so the 19th and 22nd also happened, but their log entries were not found and they are not counted. We put the laptop to sleep from about 08:20 to 08:42. From midday the thread sampled free while 188 to 192 python and 191 to 196 bash processes ran, about 150 of them our own automation: hours 11:00 to 16:00 read medians of 4.6 to 9.3 s.
- **2026-12-04.** Every hour red. The 09:00 hour's median of 34,164 ms (p95 49,708 ms, 9 failed) is the worst hour of the fortnight. The daemon replaced itself at 04:31 at 5,885 MB and again just before midnight past 7,000 MB. Restarts on a busy thread at 10:22, 13:50 and 23:03. After 13:50 the thread read free and hooks waited on 157 bash, 140 python and 109 console-host processes. Once our automation slowed down in the afternoon, the hours 17:00 to 22:00 read 698 to 863 ms.
- **2026-12-05.** Every hour red; no hour under 875 ms. Six restarts on a busy thread, at 01:58, 07:41, 11:59, 14:59, 19:58 and 23:59, most with the thread in process starts. At 07:07 the laptop ran 915 processes at 47% CPU, most of them other projects' jobs.
- **2026-12-06.** Every hour red; the worst day of the fortnight by pooled figures: median 4,478 ms, p95 22,673 ms, 9,298 hooks at 8 s or more. From about 09:00 to 17:00 the stall samples read the thread free while the laptop held 212 to 235 python processes, mostly our own automation; those hours read medians of 4.0 to 11.7 s. Restarts on a busy thread at 06:41, 20:05 and 20:59; the daemon replaced itself near 19:30 at 4,633 MB.
- **2026-12-07.** Our automation's dispatcher left the laptop at 02:19 and its last jobs by 05:28. The language packs moved to 0.2.0 at 05:36; a restart on a busy thread followed at 05:42. Hours 07:00 to 11:00 still read medians of 6.4 to 11.3 s with the thread free, while 156 bash and 113 python processes ran, 98 of them bash login shells left by Claude sessions. We paused and rebooted the laptop near 11:50 to 11:58; the 12:00 hour held 13,117 hooks as every session restarted. From 17:00 every hour read under 650 ms, and 19:00 (239 ms, p95 916 ms) was amber.
- **2026-12-08.** The best day of the fortnight: pooled median 325 ms, p95 1,469 ms, 36 hooks at 8 s or more, none failed, and no restart by us. 8 amber hours, from 12:00 to 22:00, at medians of 196 to 277 ms; the 13:00 hour's 196 ms is the lowest hourly median of the fortnight. The daemon replaced itself near 03:10 at 5,848 MB. We paused laptop work from about 09:34 to 11:03 without a reboot; the 10:00 hour has no hook. A light day: 20,750 hooks.
- **2026-12-09.** Hours 00:00 to 10:00 read medians of 227 to 683 ms, 8 of them amber. The daemon ended by itself six times, each near 4 to 5 GB: 08:57:52, 11:16:13 (JavaScript heap exhaustion), 15:45:41, near 20:29, and twice more before midnight; the fifth end's time is not in the log entries read. One restart on a busy thread at 19:11. Load rose in the afternoon (5,192 to 6,643 hooks an hour from 14:00 to 16:00) and the 18:00 hour read 2,225 ms.
- **2026-12-10.** Every hour red. The day's first restart came at 07:11, while our cleanup job removed about 390 of the repository's 457 worktrees; 71 were left. Hours 14:00 to 16:00 read medians of 1.5 to 2.1 s with the thread busy in Git starts at each code-rule refresh. That evening the cause was filed as #1592: a session killed without SessionEnd whose worktree was then removed makes the daemon start Git about twice a second. After the restart at 19:01 the hours 19:00 to 22:00 read 516 to 583 ms. The daemon had also ended by itself once after midnight.
- **2026-12-11.** Every hour red; 3 failed hooks, in the 14:00 and 16:00 hours. Medians climbed from 478 ms at 04:00 to 1,236 ms at 09:00 as the daemon aged; #1592's fix, #1602, merged on main that morning but was not in build 28. Restart on a busy thread at 16:23 after two status readings went unanswered, 72.8% of the sample in Git starts; the hours 17:00 to 23:00 then read 319 to 648 ms. A light day: 25,335 hooks.
- **2026-12-12.** Restart on a busy thread at 07:46; the 07:00 hour read 1,644 ms with 388 hooks at 8 s or more. The daemon replaced itself between 10:55 and 11:55. Build 30 has served since 20:34, after a database upgrade of about six minutes, with seven Node rules on Log by our choice; the 20:00 hour holds the switch and 52 waits of 8 s or more, gathered in the upgrade. Build 30's hours 21:00 to 23:00 read 496 to 521 ms with no hook at 8 s or more and a working set near 1 GB: fewer long waits than build 28, but still red.
- **2026-12-13.** Build 30, no restart. We paused all work near 09:15 for a power outage and resumed near 17:48: hours 10:00 and 12:00 to 16:00 have no hook, and the 11:00 hour holds a single hook of 19,276 ms, which sets the day's worst hourly median; the worst hour with more than one hook is 18:00 at 969 ms. All 18 hours with hooks red, medians 441 to 969 ms. The 3 failed hooks fell in the 17:00 hour, at the resume. Of the 59 waits of 8 s or more, 10 fell in the 01:00 hour, 8 of them from another session's workflow of about ten agents reading the disk, and most of the evening's came in seconds when several sessions waited at once with the daemon idle.
- **2026-12-14.** Build 30. Four restarts on a busy thread, at 07:07, 10:04, 11:26 and 14:01: the profiles put the thread in the checkout owner lookup, rereads of missing source texts and the catalog's worktree refresh. From 05:00 the median alarm fired with the thread 91.7% idle while Defender, the search indexer and 160 Python processes (62 of them MCP servers of 15 Claude sessions) loaded the laptop. Hours 09:00 to 13:00 read 2.2 to 4.0 s with 1,273 hooks at 8 s or more. Hours 15:00 to 19:00 were light (192 to 422 hooks) at 372 to 497 ms. At 23:00 the median passed 2 s with the daemon 99% idle: the wait is the hook processes' own start, which #1641 removes.
- **2026-12-15.** Build 30; hours 00:00 to 09:00 only, read at 10:28. The night hours 01:00 to 05:00 read 480 to 1,232 ms on 58 to 289 hooks. From 06:00 the working morning brought 904 to 2,464 hooks an hour and medians of 2.2 to 5.8 s; we restarted the daemon on a busy thread at 08:05, the thread in the code-rule refresh's file reads (realpath, existsSync, readFileUtf8). 1,129 hooks at 8 s or more in ten hours, none failed.

### The three phases side by side

A phase's typical hour's median is the middle of its hourly medians. Working hours are the clock hours 08:00 to 18:00. Rates per hour and per day are computed here from the hour rows.

> **Chart, in words.** Four small bar charts compare the three phases (build 28 under heavy load, build 28 after the reboot, build 30): the typical hour's median (1,575, 544, 751 ms, against the 300 ms amber line); waits of 8 s or more per hour with hooks (283.2, 34.9, 50.0); restarts per 24 hours (6.0, 0.9, 2.0); and amber hours (2, 17, 0).

| Phase | Hours (start of first and last) | Hours read | Hooks | Typical hour's median | Working hours, typical median | Waits of 8 s or more, per hour with hooks | Restarts per 24 hours | Amber hours | Failed hooks |
| --- | --- | ---: | ---: | ---: | --- | --- | --- | --- | --- |
| Build 28, heavy other load on the laptop | 2026-12-01 00:00 to 2026-12-07 11:00 | 156 | 364,502 | 1,575 ms | 2,215 ms (64 hours with hooks) | 283.2 (43,890 in all) | 6.0 (39 named) | 2 of 155 | 56 |
| Build 28, after the reboot | 2026-12-07 12:00 to 2026-12-12 19:00 | 128 | 249,523 | 544 ms | 648 ms (55 hours with hooks) | 34.9 (4,426 in all) | 0.9 (5 named) | 17 of 127 | 16 |
| Build 30 | 2026-12-12 21:00 to 2026-12-15 09:00 | 61 | 67,115 | 751 ms | 2,184 ms (16 hours with hooks) | 50.0 (2,749 in all) | 2.0 (5 named) | 0 of 55 | 5 |

Build 30 cut the long waits and the memory against build 28 under heavy load, but its typical hour (751 ms) is slower than build 28's after the reboot (544 ms), and it had no amber hour. Restarts went from 6.0 a day to 0.9 after the reboot, and back up to 2.0 on build 30. In working hours, build 30's typical hour waited 2,184 ms, close to the first week's 2,215 ms. On 14 and 15 December our samples put the daemon's busy main thread in the catalog's worktree refresh, the lookup of which checkout owns a file, and re-reads of missing source texts. Section 11's catalog group works on all three. In the slow hours with an idle daemon, the wait was the hook processes' own start, which #1641 removes.

## 4. The two weeks on one line

*When did the stalls, reboots, builds, load runs and merges happen?*

This chart lines up everything that has a time on the laptop's clock. Shaded bands are the three phases. Read it left to right.

> **Chart, in words.** Seven rows over 1 to 15 December. The build row shows build 28, then build 30 from 12 December 20:34. Red ticks are our 49 restarts of a stalled daemon: they crowd the first week, thin out after the 7 December reboot and return on 14 December with four. Orange marks are the 11 times the daemon ended by itself, six of them in the 16 hours from 08:57 on 9 December. The load-test row (section 5) shows one run that met the conditions for a fair verdict, on 14 December. The bottom row counts our merged pull requests per UTC day, 71 in all, with a peak of 22 on 2 December. Every event is in the table of every laptop event at the end and every merged pull request in the table of our merged pull requests at the end.

## 5. Does Rerail keep up under a heavy load?

*When many sessions work at once on a busy machine, how long do hooks wait, and does every rule break still reach the agent in time?*

The load test is our script that drives Rerail the way a busy team would. It runs on a Windows 11 virtual machine with 8 processors, with about 190 worktrees and many sessions at once. In each run the script sends the same tool calls twice, once through Claude Code's hooks and once through Codex's: 2,926 calls in each half on 14 December. We call the two halves a pair. The script also runs one real agent turn, and sends probes, small requests that ask the daemon whether it is alive. The first minutes are a warm-up while the daemon's first pass reads the 18 checkouts it starts with; the figures below count hooks after the warm-up.

A run is judged only when both halves are fair to compare: one build, one script, the same rule packs, every call sent as planned, the real sessions cleaned up, and the machine alone, with no other work above half a core. Our criterion for this test asks, under each agent, for:

- daemon CPU at most 50% of a core on average and 80% in the busiest minute;
- heap growth at most 5 MB a minute and resident memory growth at most 20 MB a minute;
- hook p95 at most the agent's floor plus 500 ms, and no hook over 5,000 ms;
- no failed, timed-out or lost hook, and every probe answered;
- every planted break steered in the edit's own answer.

### What 'steered in the edit's own answer' means

Among the script's edits we plant, on purpose, edits that break a rule Rerail is set to steer: 32 in each half of the runs of 7 December, 21 from 8 December on. On 14 December the rule was a Python `assert`, which a Bandit rule in the Python pack flags. 'Steered in the edit's own answer' means Rerail's warning comes back to the agent inside the reply to that same edit. The agent then sees the broken rule before its next step and can fix it at once. That is Rerail's main promise, and the strictest bar we hold it to. A steer can also come later in the same turn, at a later tool call or at the turn's end; in a later turn; after the run's time window closed; or never.

### What each night produced

We meant to run a pair every night from 4 December. The chart shows what each night gave.

> **Chart, in words.** One mark per attempt, by night, 4 to 15 December. Only 14 December has a filled dot: the one judged run. On 7, 8, 9 and 12 December a Windows run gave figures but could not be judged, mostly because other work shared the machine. 6 December and three Linux attempts (7, 8 and 15 December) gave no figures. On six nights a planned run did not start or measured nothing: other work held the machine, the window was too short, or a configuration was missing. Every run and empty night is in the table of every load run at the end.

### Hook p95 against each agent's limit

For each agent the limit is its floor plus 500 ms. The chart draws each half as a stem from the floor up to its p95. The black tick is the limit, and the thick part of the stem is the excess over it.

> **Chart, in words.** Seven runs with figures, two stems each. In the judged run of 14 December, Claude Code's p95 was 819 ms against a 617 ms limit (202 ms over) and Codex's 1,557 ms against 892 ms (665 ms over). In the unjudged runs, Claude Code stayed under its limit only in the two pack comparisons of 7 December; Codex was over its limit in every run.

### When each planted break got its steer

> **Chart, in words.** One bar per half of each run with figures, split by when its planted breaks got their steer. In the runs of 7 to 12 December most breaks were never steered. On 14 December none came in the edit's own answer: 10 (Claude Code) and 11 (Codex) came later in the same turn, 4 and 5 in a later turn, 1 each after the window, and 6 and 4 never.

On 7 December the count was 0 of 32. That night's run was not judged, because its two halves did not meet the conditions for a fair comparison, but none of its 32 planted breaks was steered in place either; most of them broke a rule the Python pack had turned off, so no steer was due. On 14 December, in the first judged run, the count was 0 of 21 under each agent. Of the 21, 15 under Claude Code and 17 under Codex got their warning later, at the end of the agent's turn or after a later edit; 6 under Claude Code and 4 under Codex never got one.

### Why the breaks were late or lost

We read the run's records for every break that missed its own answer. Two causes explain them:

1. Late. On a busy machine the check ended after the edit's answer had gone. Three things held it up: hooks overlapped within one session; every check of a checkout waited in one queue (#1460), where 22 and 21 checks waited 600 s and never started; and a scan of the catalog held the daemon's main thread, 24.4% and 16.5% of its samples. Turn ends also waited about 15 s for checks to settle.
2. Lost. All ten breaks that were never steered, 6 under Claude Code and 4 under Codex, were checks that waited past their 60-second queue limit. Rerail then recorded each one as finished with nothing found, and did not try again. In eight of the ten the agent wrote nothing more to that file; in the other two it only appended to it.

*Which change fixes which cause*

| Cause | What fixes it | Pull request |
| --- | --- | --- |
| Lost: a check expires in its queue | An expired check runs again, and its finding reaches the agent at its first chance | #1718 |
| Late: the catalog scan holds the main thread | The catalog reads only what changed | #1715 |
| Late: the hook's answer waits at the start | A hook answers before the daemon finishes loading | #1716, #1641 |
| Late: a rule pack is prepared on the edit's path | A pack is prepared before the session needs it | #1717 |
| Late: hooks overlap within a session | Edit checks run outside the session's queue | #1718 |

Our target is 21 of 21 under each agent. The next judged load run reads it again once these pull requests merge.

### The judged run, check by check

Run c1-w-7a224284-1214: the Windows 11 virtual machine, Rerail main 7a22428435, night of 14 December, 01:02 to 02:06. These checks count hooks after the daemon's first pass over its 18 checkouts, so the p95 here (786 and 1,639 ms) differs from the p95 after warm-up above (819 and 1,557 ms). The run's build did not record lost hook events.

Before the load began, a probe edit in Python and one in TypeScript were each steered: under Claude Code later in the same turn, at the Stop hook, after 10.897 and 10.688 s; under Codex in a later turn, at UserPromptSubmit, after 11.946 and 11.768 s. In the real agent turn, each agent wrote the file exactly and read it back, and neither got a steer in that turn. Codex got it in the follow-up turn; Claude Code got none through the follow-up, which ended 136.08 s after the write turn.

| Check | Claude Code | Codex |
| --- | --- | --- |
| The daemon stays alive to the end | met | met |
| CPU mean, at most 50% of a core | met: 32% | met: 35% |
| Busiest minute, at most 80% of a core | met: 42% | met: 45% |
| Heap growth, at most 5 MB a minute | met: 0.7 MB a minute | met: 0.6 MB a minute |
| Resident memory growth, at most 20 MB a minute | met: 1.1 MB a minute | met: 1 MB a minute |
| Hook p95, at most the floor plus 500 ms | not met: 786 ms (limit 617 ms) | not met: 1,639 ms (limit 892 ms) |
| Slowest hook, at most 5,000 ms | not met: 16,493 ms | not met: 18,008 ms |
| No failed, timed-out or lost hook | met: 0 failed, 0 timed out, lost events not recorded | met: 0 failed, 0 timed out, lost events not recorded |
| Every probe answered | met: /healthz 120 of 120, /api/presentation 120 of 120 | met: /healthz 120 of 120, /api/presentation 120 of 120 |
| Planted breaks steered in the edit's own answer | not met: 0 of 21 in the edit's own answer; 10 later in the same turn | not met: 0 of 21 in the edit's own answer; 11 later in the same turn |

Why the early runs could not finish their warm-up: on 9 December, under the same load, the daemon had read 11 of its 18 checkouts after 20 minutes, about 92 s per first read; at that rate the 18 would take 2,220 s.

## 6. How much of our benchmark plan has run?

*Beyond the nightly load test, which measurements did we plan, and which have run?*

On 6 December we wrote a benchmark plan of 20 sets and 161 cells a cycle. A cell is one measurement on one machine with one agent. A set is a group of cells that run together: at each landing of a change on main, each night, each week or each release. Most sets needed work before they could run; the codes in the table name it.

> **Chart, in words.** One block per set, grouped by when it runs, labelled with its number of cells. One set has run: the nightly Windows load test, 2 of the 161 cells. The nightly Linux load test was tried on 7, 8 and 15 December and gave no figure. The other 18 sets have never been tried.

| Set | When it runs | Cells | Run so far | Needed first (codes below) |
| --- | --- | ---: | --- | --- |
| landing-hook-cost-linux | landing | 2 | never tried | N6 |
| c1-nightly-windows | nightly | 2 | ran | N1, N2, N3, N4, N5 |
| c1-nightly-linux | nightly | 2 | tried, no figures | N1, N2, N3, N4, N5 |
| hook-cost-nightly-windows | nightly | 2 | never tried | N6 |
| correct-nightly-linux | nightly | 6 | never tried | N5, N7 |
| correct-nightly-windows | nightly | 6 | never tried | N5, N7 |
| real-code-windows | weekly | 12 | never tried | N1, N2, N8 |
| real-code-linux | weekly | 12 | never tried | N1, N2, N8 |
| cold-start-weekly | weekly | 8 | never tried | N1, N2, N8 |
| git-ops-timing-weekly | weekly | 4 | never tried | N7, N8 |
| docker-weekly | weekly | 2 | never tried | N1, N2, N12 |
| working-day-weekly | weekly | 1 | never tried | N1, N2, N9 |
| hosted-pairs-weekly | weekly | 4 | never tried | N1, N2, N10 |
| app-real-weekly | weekly | 4 | never tried | N14 |
| correct-weekly-sweep | weekly | 40 | never tried | N5, N8 |
| release-cloud | release | 36 | never tried | N11 |
| release-macos | release | 8 | never tried | N10, N11 |
| release-wsl2 | release | 4 | never tried | N11, N13 |
| release-update | release | 4 | never tried | N9 |
| release-app | release | 2 | never tried | N14 |

| Code | What was needed | Sets that need it |
| --- | --- | --- |
| N1 | a first pass the load script can see end, on main | c1-nightly-windows, c1-nightly-linux, real-code-windows, real-code-linux, cold-start-weekly, docker-weekly, working-day-weekly, hosted-pairs-weekly |
| N2 | Codex as a client of the load script, with a Linux form | c1-nightly-windows, c1-nightly-linux, real-code-windows, real-code-linux, cold-start-weekly, docker-weekly, working-day-weekly, hosted-pairs-weekly |
| N3 | one command per run, a real session in each half | c1-nightly-windows, c1-nightly-linux |
| N4 | results kept per cell (cell.json, a leaderboard) | c1-nightly-windows, c1-nightly-linux |
| N5 | the load script records and judges each planted break's steer | c1-nightly-windows, c1-nightly-linux, correct-nightly-linux, correct-nightly-windows, correct-weekly-sweep |
| N6 | the hook-cost run moved into the load script | landing-hook-cost-linux, hook-cost-nightly-windows |
| N7 | use-case scripts: shell writes, copies, child agents, Git operations | correct-nightly-linux, correct-nightly-windows, git-ops-timing-weekly |
| N8 | real codebases fetched to each machine | real-code-windows, real-code-linux, cold-start-weekly, git-ops-timing-weekly, correct-weekly-sweep |
| N9 | long and update runs: an 8-hour day, rerail update | working-day-weekly, release-update |
| N10 | a run on a GitHub-hosted runner (macOS, Linux arm64) | hosted-pairs-weekly, release-macos |
| N11 | a cell on a virtual machine from Rerail's environment list | release-cloud, release-macos, release-wsl2 |
| N12 | Rerail inside a Docker container | docker-weekly |
| N13 | WSL 2 (an Azure virtual machine, or nested virtualization on the load machine) | release-wsl2 |
| N14 | the ChatGPT desktop app on a test machine, which needs our sign-in | app-real-weekly, release-app |

Our benchmark store, the file that keeps every result, was last written on 9 December 2026 at 09:39. It holds 163 records: 1 plan definition, 2 load attempts, 10 cells, 16 excluded checks, 62 samples, 24 laptop hours, 9 CI readings, 3 criteria readings, 32 assessment rows, 4 single readings. The judged run of 14 December and every later before-and-after figure are not in it yet.

*Gaps in benchmark coverage*

| # | Gap in what the plan covers | What stands in the way |
| --- | --- | --- |
| B1 | The Linux load test gave no figure in three tries | On 7 December the checkout held Git LFS pointers, so the hook install failed. On 8 and 15 December the load machine had no Linux job client configuration. Owed: the Linux client configuration on the load machine, a credential step we must approve before it is done. |
| B2 | 18 of the 20 benchmark sets have never been tried | By the 6 December plan each of them needs at least one piece of work coded N6 to N14 in the table above. The two ChatGPT app sets need our sign-in (N14). |
| B3 | The benchmark store stops at 9 December | The store was last written on 9 December at 09:39 (163 records), so the judged run of 14 December and every later before-and-after figure are outside it. |

## 7. How far is Rerail from our criteria?

*We wrote eight criteria that Rerail must meet before we call it ready for daily use. Which does it meet, and what moved in two weeks?*

Each criterion is read under each agent we test: Claude Code; Codex, from 4 December; and Antigravity, from 12 December. The assessment of 3 December read Claude Code alone against seven criteria. The eighth, on Rerail's CI, joined on 7 December. The assessment of 15 December at 06:14 reads all eight under all three agents.

| # | Criterion | What it asks | 3 Dec, Claude Code | 15 Dec, Claude Code | 15 Dec, Codex | 15 Dec, Antigravity |
| ---: | --- | --- | --- | --- | --- | --- |
| 1 | Under load | Under a heavy scripted load on Linux and Windows 11: daemon CPU at most 50% of a core on average and 80% in the busiest minute, heap growth at most 5 MB a minute, hook p95 at most the floor plus 500 ms, no failed hook, every probe answered, every planted break steered in the edit's own answer. | not read | not met | not met | not met |
| 2 | All on, with their rules | Rerail runs in all 17 of our repositories, each with every rule we turned on. | not met | not met | not met | not met |
| 3 | A working day | Over the last 8 working hours with all 17 repositories on: hook waits, failed hooks, status answers, recorded events, processor and memory each amber or better. | not met | not met | not met | not met |
| 4 | Steering proven | A known rule break is steered in a live session with the edit's own answer, and Rerail's record of its rules matches the sessions run. | not read | half read | not met | not met |
| 5 | Unseen | Rerail leaves no file outside its home folder and nothing of its own in a working tree, and gives the agent no needless instruction. | not met | not met | not met | not met |
| 6 | Upstream | The laptop runs a published Rerail release with none of our patches. | not met | not met | not met | not met |
| 7 | Comes back by itself | After a sleep, an update or a daemon that ended, the next tool event is served with nothing typed. | not read | not met | not met | not met |
| 8 | CI and tests stay fast and steady | Rerail's own CI: main green 95% of the time or more, no test case that fails by chance, even test shards, a current timing table. | not a criterion yet | not met | not met | not met |

*Why each criterion reads as it does*

| # | On 15 December | On 3 December |
| ---: | --- | --- |
| 1 | The first judged load run (Windows 11, Rerail main 7a22428435, night of 14 December) met five figures under both agents: 0 failed hooks in 5,904 and 5,892, daemon CPU 32 and 35% of a core at the mean and 37 and 42% in the busiest minute, heap growth 0.6 MB a minute, 108 of 108 probes. It missed two: hook p95 819 ms on a 117 ms floor under Claude Code (limit 617 ms) and 1,557 ms on 392 ms under Codex (limit 892 ms); and 0 of 21 planted breaks steered in the edit's own answer, 6 and 4 never steered. Antigravity: Rerail has no support for it at main 8727ee261e. | Not read at build 28 (last met at build 12, on 18 November, against older criteria). |
| 2 | 17 of 17 repositories started, but 39 pack rules wait for their packs' next versions, and the seven Node rules run on Log in 144 checkouts until #1659 is fixed. Under Codex, four set-up checks are not met. No Antigravity support. | 17 of 17 started; 39 pack rules wait for their packs' next versions. |
| 3 | The laptop's hours ending 02:55, 03:55, 04:55 and 05:55 on 15 December read medians of 530, 1,734, 563 and 780 ms (amber is 300 ms) and p95 of 2,270 to 3,762 ms (amber is 1 s), none failed. The laptop's hook reader finds no Codex records. No Antigravity support. | Hours ending 00:55 to 06:55: medians 434 to 3,160 ms, p95 2,992 to 20,631 ms; 23 daemon stalls in 24 hours (about one every 70 minutes), each with the main thread busy in the worktree walk's file reads (realpath, existsSync, readFileUtf8); hooks also waited 8 to 9 s on the native engine with the main thread free. |
| 4 | Half read under Claude Code: /rerail-show-me steered a break with the edit's own answer on 8 December, but the check of Rerail's rule record against the session transcripts is not read, so there is no verdict. Under Codex (run 5, published 0.2.6), a file copy made with cmd.exe went unsteered while a redirect of the same bytes was steered 5.2 s later. Antigravity: no support, and its IDE waits at Google's sign-in for us. | Not read at build 28. |
| 5 | Neither 'files left outside Rerail's home' nor 'nothing of Rerail's in a working tree' has a meter yet; one needless instruction on 26 November. Under Codex no Rerail footer shows. No Antigravity support. | One needless instruction (26 November); the two file checks have no meter. |
| 6 | The laptop runs our build 30, not a published release. #1641 passes its checks and waits for its code owner's approval; 0.3.0 is on main and not released. Codex run 5 at the published 0.2.6 met 0 of 16 Codex checks. | The laptop runs our build 28, not a published release. |
| 7 | Two of three read: sleeps, a reboot and eight daemons that ended all served the next tool event with nothing typed. The update reading waits for a release. Under Codex, the first edit after a daemon restart got no check and no steer. | Not read. |
| 8 | One reading for all agents, over 1,120 pull-request runs to 15 December: main green 64.80% of the time (level 95%); 885 test cases passed on rerun, 875 of them with no open issue or pull request; the slowest unit-test shard 34.34% (Linux) and 84.55% (Windows) over an even split (level 5%); the timing table 29.22% and 54.89% off, with 33 files missing. The longest job, 8.74 min, is green. | Not a criterion yet; it joined on 7 December. |

### Start, now and target

Five figures sum up the distance. 'Planted breaks steered in the edit's own answer' counts the rule breaks we plant in the load test (section 5) that got Rerail's warning inside the reply to the edit itself: 0 of 32 on 7 December, 0 of 21 on 14 December, and the target is all of them.

> **Chart, in words.** One track per measure: a ring at the start, a dot for now, a black tick at the target, and a red stretch for the gap still open. The laptop's typical hour moved from 1,575 ms to 751 ms against a 300 ms target. The load p95 under Claude Code moved from 613 to 819 ms against 617 ms, and under Codex from 1,566 to 1,557 ms against 892 ms. Planted breaks steered in the edit's own answer and criteria met both stayed at 0.

| Measure | Start | Now | Target |
| --- | --- | --- | --- |
| Laptop hook wait, typical hour's median | 1,575 ms (1 to 7 December, build 28 with heavy other load) | 751 ms (build 30, 12 to 15 December; 2,184 ms in working hours) | 300 ms (amber; green is 150 ms) |
| Load hook p95, Claude Code | 613 ms (7 December nightly pair, not judged; limit 609 ms) | 819 ms (14 December, judged) | 617 ms (its floor of 117 ms plus 500) |
| Load hook p95, Codex | 1,566 ms (7 December nightly pair, not judged; limit 885 ms) | 1,557 ms (14 December, judged) | 892 ms (its floor of 392 ms plus 500) |
| Planted breaks steered in the edit's own answer | 0 of 32 (7 December nightly pair, not judged, each agent) | 0 of 21 (14 December, judged, each agent) | 21 of 21 (every break, under each agent) |
| Criteria met | 0 of 7 (3 December, Claude Code only) | 0 of 8 (15 December, under each of Claude Code, Codex and Antigravity) | 8 of 8 (under each agent) |

### What moved inside the criteria

| Measure | Start | Now | Source |
| --- | --- | --- | --- |
| Criteria met | 3 December 07:34: 0 of 7, read under Claude Code only, at combined build 28 | 15 December 06:14: 0 of 8 under each of Claude Code, Codex and Antigravity. Codex joined on 4 December, the CI goal on 7 December, Antigravity on 12 December | assessment of 3 December; assessment of 15 December |
| Under load: the load test | 3 December: not read at build 28 (last met at build 12 on 18 November, under older criteria) | 14 December: the first judged run failed under both agents. Met: failed hooks, CPU, heap, probes. Missed: hook p95 and steers | assessment of 3 December; our targets file |
| Planted breaks steered under load | 7 December, three unjudged pairs at main: no planted break steered under either agent (most broke a rule the Python pack holds off) | 14 December, judged run: 0 of 21 steered in the edit's own answer; 6 (Claude Code) and 4 (Codex) of 21 never steered. The finding-delivery change (#1718) took the never-steered count from 5 and 6 of 21 to 0 on its author's own script on Linux. The lost-checks change read 0 of 21 unsteered on both main and its own commit at 8 sessions on a shared Linux server, so no steer gain is measured for it, and no change has run on the Windows load test that failed | our targets file; our metrics file; our run log; F6, F14 and F15 |
| Hook p95 under load, after warm-up | 7 December, unjudged pairs: 453 ms under Claude Code (floor 110 ms), 1,034 ms under Codex (floor 375 ms) | 14 December, judged run: 819 ms on a 117 ms floor, 1,557 ms on 392 ms. The two nights ran different versions of the load script, so the figures do not compare one to one | our targets file; our metrics file |
| Laptop hook wait (a working day) | 3 December, hours ending 00:55 to 06:55: medians 434 to 3,160 ms, p95 2,992 to 20,631 ms | 15 December, hours ending 02:55 to 05:55: medians 530 to 1,734 ms, p95 2,270 to 3,762 ms, none failed. The best stretch of the two weeks was 8 December, hours ending 13:55 to 18:55: medians 206 to 252 ms, p95 640 to 1,068 ms | assessment of 3 December; our targets file |
| Daemon stalls and restarts | 3 December: 23 stalls in 24 hours, about one every 70 minutes | 15 December 02:55 to 05:55: no stall, no restart. 14 December still had four restarts on a busy thread (07:07, 10:04, 11:26, 14:01) | assessment of 3 December; our targets file |
| What the daemon's main thread does when busy | 3 December: the worktree walk's file reads (realpath, existsSync, readFileUtf8) | 15 December 08:00: 54.5% of a 30 s sample in the catalog's worktree refresh, self time realpath 20.1%, existsSync 10.9%, readFileUtf8 10.8%, the same three calls; 33.3% under event ingest in checkout path lookups; 41.3% idle. At 08:59 the thread was 82.6% idle | assessment of 3 December; daemon samples of 15 December, 08:00 and 08:59 |
| Daemon memory on the laptop | 3 December: up to 3,207 MB | 15 December night: working set 775 to 1,097 MB (green is 600 MB, amber 1,500 MB) | our targets file; our metrics file |
| Steering proven | 3 December: not read at build 28 | 8 December: /rerail-show-me steered with the write's own result in a live Claude Code session; the check of Rerail's rule record against the transcripts not read; no Codex or Antigravity verdict | assessment of 3 December; our targets file |
| Comes back by itself | 3 December: not read | Two of three read: sleeps, a reboot and eight ended daemons came back with nothing typed; the update not read | our targets file |
| CI stays fast and steady | 7 December 23:05, first full read over 1,165 runs: main green 63.04%, longest job 11.42 min, CI 13.80 min median and 29.43 min p90, shards 9.60% and 21.13% over even, 19.57% cold, timing table 49.35% and 49.60% off with 51 and 52 files missing | 15 December 06:15 over 1,120 runs: main green 64.80%, longest job 8.74 min (green), CI 12.18 min median and 33.37 min p90, shards 34.34% and 84.55% over even, 13.66% cold (amber), timing table 29.22% and 54.89% off with 33 files missing. Cases passed on rerun read 80 then and 885 now: the reader counts each case of a failed file since 10 December, so the two do not compare | our targets file; our metrics file |
| Our fixes upstream | 3 December: 183 of our pull requests merged since 11 November; the laptop on build 28 | 22 more merged from 10 to 14 December (a count from our targets file; 3 to 9 December not counted); the laptop on build 30 since 12 December 20:34; #1641 waits for its code owner | assessment of 3 December; our targets file |
| Codex | Not in the criteria on 3 December. Run 2 (from 4 December): 0 of 16 Codex checks met | Run 5 at the published 0.2.6 (10 December): 0 of 16 met, 10 not met, 6 in part; first judged load run under Codex on 14 December | our targets file; our metrics file |
| Antigravity | Added 12 December | No Rerail host at main 8727ee261e; #1658 asks the maintainers. The signed-in CLI probe of 13 December, with a stand-in plugin, delivered text to the agent on all four steering channels | our metrics file |

### Rerail's CI on 9 December

Between the readings of 7 and 15 December above, our reading of 9 December gave these levels for Rerail's CI:

| Measure | Green level | 9 December | Level |
| --- | --- | --- | --- |
| main is green | 95% or more | 67.28% of the window green | red |
| Test cases that fail by chance | 0 open | 75 cases passed on rerun; 69 without an open issue or PR; 9 rerun failures not fully named | red |
| The longest job of a pull request's CI | 10 minutes or less | 11.61 min median of the longest job in 1184 PR runs | amber |
| A pull request's CI, from push to its last job | a median of 15 minutes or less and a p90 of 25 | 14.28 min median; 30.15 min p90 over 1184 PR runs | amber |
| Red jobs a pull request did not cause | 2 or fewer a week | 0.00 unrelated red jobs per week (0 confirmed); 940 jobs could not be attributed | not read |
| The slowest unit-test shard against an even split | 5% over or less | linux +23.92% over even; win32 +39.63% over even | red |
| Runs that start with a cold compile cache | 1 in 20 or fewer | 19.38% cold (231 of 1192 PR runs) | red |
| The unit-test timing table against measured times | within 10% and no file missing | linux +49.29% from table, 60 files missing; win32 +59.06% from table, 61 files missing | red |
| The tests our pull requests add or change meet the maintainers' testing rubric | all SOUND or MINOR | From 01:57 to 05:55 on 9 December: 0 of 1 (WEAK: the combined head of #1527 and #1529, since withdrawn). | red |

## 8. What the changes do: all 105 figures

*For each change we measured, how far did it move each figure, and in which direction?*

Each figure compares Rerail's main branch (before) with the same code plus one change (after), on the same machine, unless its row says otherwise. Combined builds compare our older build with our newer one. The sources give 105 such figures from 39 changes, read from 1 to 15 December. Each has a number, F1 to F105, in the order our source file runs.json lists them. Each row names where the figure was first written down: our run log (a dated log of every measurement and decision we make), our targets file, or the change's pull request description.

Lower is better for every figure except three that count steered breaks or steered probes (F11, F16 and F17). Better and worse are this report's reading. Ratios such as '32 times lower' are computed here from the two figures.

> **Chart, in words.** Each dot is one figure, placed by how many times better (right) or worse (left) its change made it, on a logarithmic scale; the centre line is no change. Rows are the groups of sections 9 to 16. Filled dots are merged pull requests, diamonds #1641, rings code not yet in a pull request. Figures that went to 0, or started at 0, have no ratio and sit in the side bands. Eight figures got worse: F5 and F13 in the turn-end group, F89 in the Git group, and F95, F97, F102, F103 and F104 among the combined builds.

| Group | Pull request | Figures | Better | Worse | No change | Section |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Hooks: a hook answers before the daemon finishes loading | #1716, with #1641 | 13 | 13 | 0 | 0 | 9 |
| Turn end: every check runs and its findings reach the agent | #1718 | 30 | 27 | 2 | 1 | 10 |
| Catalog and sessions: read only what changed | #1715 | 25 | 25 | 0 | 0 | 11 |
| Rule engine: prepare rule packs off the edit's path | #1717 | 9 | 8 | 0 | 1 | 12 |
| Storage: Rerail's own files survive damage and keep no secrets | #1714 | 0 | 0 | 0 | 0 | 13 |
| Git: Git's answers and Windows paths agree with Git | #1713 | 1 | 0 | 1 | 0 | 14 |
| Changes already merged | already merged | 16 | 16 | 0 | 0 | 15 |
| Combined builds 29 and 30 | none: our combined patches | 11 | 6 | 5 | 0 | 16 |

The storage group has no before-and-after figure yet. Its section says what it changes and which gaps it works on.

## 9. Hooks: a hook answers before the daemon finishes loading

*Can a hook give the agent its answer without waiting for slow loading, at the start of a session and at every tool call?*

Every tool call starts a hook program, and the first hook of a session may also wait for the daemon to start. This group cuts what a hook loads before it sends its event, and lets the first hook answer while the daemon is still starting.

Pull request: #1716. It builds on #1641, which is open and waits for its code owner's approval: #1641 makes a command hook send its event without loading the local database first. The group adds: a hook on plain HTTP loads neither the Undici fetch library nor TLS; Git, semver and the status line leave the hook's start; a hook proves the daemon is there once, not twice; the first SessionStart answers before the daemon finishes starting (fixes #994); and the other fixes for a newly started daemon.

We measured on Windows 11 and Linux. The start-up fixes together ran on a Windows 11 test machine with nothing else running, at 1 and 4 sessions, and on a Linux desktop. The smaller changes were timed by their authors; each pull request description names the machine and how many times main and the change alternated.

**Five start-up fixes measured together, #1641 among them** (branch, now in #1716).

| F | What it measures | Machine | Before | After | Result | Notes | Source |
| --- | --- | --- | ---: | ---: | --- | --- | --- |
| F57 | all-hook median, 1 session | Linux desktop | 192.4 ms | 67.3 ms | 2.9 times lower | module load about 85 to 11 ms | our run log, 2026-12-11 |
| F58 | all-hook median, 1 session | Windows 11 test machine, nothing else running | 250.3 ms | 115.0 ms | 2.2 times lower | green by our level | our run log, 2026-12-11 |
| F59 | all-hook p95, 1 session | Windows 11 test machine, nothing else running | 987.3 ms | 761.0 ms | 23% lower | held by native Edit and Write checks, about 680 ms | our run log, 2026-12-11 |
| F60 | all-hook median, 4 sessions | Windows 11 test machine, nothing else running | 269.8 ms | 117.1 ms | 2.3 times lower | p95 1,157 to 1,120 ms | our run log, 2026-12-11 |

**#1641: a command hook sends its event without loading the local database first** (open pull request, the base of #1716).

| F | What it measures | Machine | Before | After | Result | Notes | Source |
| --- | --- | --- | ---: | ---: | --- | --- | --- |
| F61 | all-hook median, 1 session, #1641 alone on main | Windows 11 test machine, nothing else running | 250.3 ms | 167.9 ms | 33% lower | three other start-up fixes alone on main: 232.5, 247.9 and 249.7 ms (no gain) | our run log, 2026-12-11 |
| F62 | Claude Code hook: first line to request sent, median | Linux x64 (i5-14400), load 9.2 to 9.6 | 150.03 ms | 89.19 ms | 41% lower | p95 189.22 to 111.83 ms; waits for its code owner's approval | the change's pull request description, 2026-12-14 |
| F63 | Claude Code hook: import alone, median | Linux x64 (i5-14400), load 10.0 to 10.3 | 113.56 ms | 56.94 ms | 50% lower | p95 192.60 to 99.47 ms | the change's pull request description, 2026-12-14 |
| F64 | built Claude Code hook size | Linux x64 | 3,228,262 bytes | 1,157,407 bytes | 2.8 times lower | Codex 3,223,693 to 1,152,696; Cursor 3,237,561 to 1,168,117 | the change's pull request description, 2026-12-14 |

**A hook on plain HTTP loads neither the Undici fetch library nor TLS** (branch, now in #1716).

| F | What it measures | Machine | Before | After | Result | Notes | Source |
| --- | --- | --- | ---: | ---: | --- | --- | --- |
| F67 | hook import median | Linux x64 | 96.42 ms | 78.18 ms | 19% lower | Windows 94.80 to 90.92 ms on different machines | the change's pull request description, 2026-12-11 |

**Git, semver and the status line leave the hook's start** (branch, now in #1716).

| F | What it measures | Machine | Before | After | Result | Notes | Source |
| --- | --- | --- | ---: | ---: | --- | --- | --- |
| F68 | installed hook import median, on top of #1641 | Linux x64 | 47.8 ms | 45.12 ms | 6% lower | the drop from 99.2 to 47.8 ms is #1641's own; on Windows on top of #1641 51.45 to 51.18 ms; this change alone 91.26 ms on Linux and 120.32 ms on Windows (worse) | the change's pull request description, 2026-12-11 |

**A hook proves the daemon is there once, not twice** (branch, now in #1716).

| F | What it measures | Machine | Before | After | Result | Notes | Source |
| --- | --- | --- | ---: | ---: | --- | --- | --- |
| F69 | daemon record reads per idle hook | Windows 11 x64 | 4 reads | 2 reads | 2.0 times lower | pipe listings 2 to 1 | the change's pull request description, 2026-12-11 |

**The first hook answers before the daemon finishes starting (fixes #994)** (branch, now in #1716).

| F | What it measures | Machine | Before | After | Result | Notes | Source |
| --- | --- | --- | ---: | ---: | --- | --- | --- |
| F70 | cold SessionStart median | Windows 11 x64 | 1,474.5 ms | 845.5 ms | 43% lower | Linux 783.5 to 460 ms | the change's pull request description, 2026-12-10 |

**#994: the approaches the fix uses, measured on main 9b91ea0d97 before it was built** (branch, now in #1716). Two approaches: the daemon loads as one bundle, and the SQLite check runs in the process that starts it.

| F | What it measures | Machine | Before | After | Result | Notes | Source |
| --- | --- | --- | ---: | ---: | --- | --- | --- |
| F71 | session start on an idle machine | Windows 11 x64 | 1,970 ms | 1,367 ms | 31% lower | on a busy machine 10,047 to 7,457 ms; a third approach read 2,196 to 276 ms idle but loses the session's start context | our run log, 2026-12-01 |

With nothing else running on Windows 11, the median hook in a fresh single session fell from 250.3 to 115.0 ms (F58), inside our green level of 150 ms; #1641 alone took it to 167.9 ms (F61). The p95 moved less, from 987.3 to 761.0 ms (F59), because the native Edit and Write checks hold about 680 ms of it. A session's first SessionStart on Windows fell from 1,474.5 to 845.5 ms (F70). F57 to F60 measure the start-up fixes together, which include #1641 and the session-watch change of section 11.

Not shown yet: the first-hook change on a busy Windows machine, and the whole group together on the load test. The open gap it works on: a session's first hook waits about 2 s on an idle machine and 7 to 9 s on a busy one (gap 14 in section 17).

## 10. Turn end: every check runs and its findings reach the agent

*When the agent ends its turn, does Rerail wait only as long as it must, and does every check's finding reach the agent?*

At the turn's end the Stop hook waits for checks still running. On main, a file-local check that waits past its 60-second queue limit is recorded as finished with nothing found, and its finding is lost (section 5). This group runs an expired check again without another write, delivers each finding at the first hook that can carry it, gives each checkout session one owner of its owed checks with a worker pool of up to 8 (fewer on a machine with fewer processors), runs edit checks outside the session's queue, and puts a time budget on the turn's end.

Pull request: #1718. It also carries two changes for #1302, an issue the maintainers own: a deadline fix, and the approach of a prototype in which the turn's end waits only for checks that can end within its wait.

We measured on Linux: the lost-checks change on the shared 16-core Linux server at 1, 4 and 8 sessions, the other changes on their authors' own eight-session script. F13 is the one Windows figure.

**Lost checks: a check that expired in its queue runs again** (branch, now in #1718). An edit whose check did not run is checked again without another write.

| F | What it measures | Machine | Before | After | Result | Notes | Source |
| --- | --- | --- | ---: | ---: | --- | --- | --- |
| F1 | turn end (Stop) p50, 8 sessions | Linux x64 server, 16 cores, shared with other work | 15,272 ms | 477 ms | 32 times lower | measured at commit d2db88f95a | our run log, 2026-12-14 |
| F2 | turn end (Stop) p95, 8 sessions | Linux x64 server, 16 cores, shared with other work | 15,412 ms | 9,147 ms | 41% lower |  | our targets file, the goal under load, 2026-12-14 |
| F3 | file-local queue wait p50, 8 sessions | Linux x64 server, 16 cores, shared with other work | 7,007 ms | 1,194 ms | 5.9 times lower |  | our targets file, the goal under load, 2026-12-14 |
| F4 | file-local queue wait p95, 8 sessions | Linux x64 server, 16 cores, shared with other work | 13,228 ms | 8,237 ms | 38% lower | target 500 ms missed | our run log, 2026-12-14 |
| F5 | turn end, 1 session | Linux x64 server, 16 cores, shared with other work | 2,254 ms | 2,822 ms | 25% higher, worse | worse at one session; a follow-up commit works on it | our targets file, the goal under load, 2026-12-14 |
| F6 | planted breaks never steered, of 21, 8 sessions | Linux x64 server, 16 cores, shared with other work | 0 breaks | 0 breaks | no change | 0 on both sides at this pairing | our targets file, the goal under load, 2026-12-14 |
| F7 | queue wait p95, 4 sessions | Linux x64 server, 16 cores, shared with other work | 11.5 s | 9.0 s | 22% lower | commit 5ce0b4adbf on main 11f474a775 | our run log, 2026-12-14 |
| F8 | queue wait p95, 8 sessions | Linux x64 server, 16 cores, shared with other work | 31.1 s | 8.0 s | 3.9 times lower |  | our run log, 2026-12-14 |
| F9 | Stop p50, 1 session | Linux x64 server, 16 cores, shared with other work | 2,855 ms | 2,620 ms | 8% lower |  | our run log, 2026-12-14 |
| F10 | Stop p95, 1 session | Linux x64 server, 16 cores, shared with other work | 7,627 ms | 6,903 ms | 9% lower |  | our run log, 2026-12-14 |
| F11 | daemon probe: expired edit steered at the first Read | Linux x64 server, 16 cores, shared with other work | 0 runs of 3 | 3 runs of 3 | from 0, better | measured at commit 5b9616bcb684; main read again later: 0 of 3 | our run log, 2026-12-14 |
| F12 | median Stop, at commit 6a6a03a0a7 | not named in the source | 191.51 ms | 171.43 ms | 10% lower | the source does not name the machine | our run log, 2026-12-14 |
| F13 | Edit hook median on a quiet machine, at commit 6a6a03a0a7 | Windows 11 x64 | 369.13 ms | 372.65 ms | 1% higher, worse | no change | our run log, 2026-12-14 |

**Finding delivery: a finding reaches the agent at its first chance** (branch, now in #1718). Delivers each finding at the first hook that can carry it; it is folded into the lost-checks change.

| F | What it measures | Machine | Before | After | Result | Notes | Source |
| --- | --- | --- | ---: | ---: | --- | --- | --- |
| F14 | planted breaks never steered of 21, 8 sessions, Claude Code | Linux x64, the change author's own load script | 5 breaks | 0 breaks | to 0 |  | our run log, 2026-12-14 |
| F15 | planted breaks never steered of 21, 8 sessions, Codex | Linux x64, the change author's own load script | 6 breaks | 0 breaks | to 0 |  | our run log, 2026-12-14 |
| F16 | breaks steered at the first hook that can carry the steer of 21, Claude Code | Linux x64, the change author's own load script | 16 breaks | 21 breaks | 31% higher, better |  | our run log, 2026-12-14 |
| F17 | breaks steered at the first hook that can carry the steer of 21, Codex | Linux x64, the change author's own load script | 15 breaks | 21 breaks | 40% higher, better |  | our run log, 2026-12-14 |
| F18 | file-local check expiries, Claude Code | Linux x64, the change author's own load script | 24 expiries | 0 expiries | to 0 |  | our run log, 2026-12-14 |
| F19 | file-local check expiries, Codex | Linux x64, the change author's own load script | 30 expiries | 0 expiries | to 0 |  | our run log, 2026-12-14 |
| F20 | queue wait p95, 8 sessions, Claude Code | Linux x64, the change author's own load script | 60 s | 7.0 s | 8.6 times lower | Codex 60 to 7.8 s; target 500 ms missed | our run log, 2026-12-14 |
| F21 | Stop p50, 8 sessions, Claude Code | Linux x64, the change author's own load script | 15.3 s | 4.1 s | 3.7 times lower |  | our run log, 2026-12-14 |
| F22 | Stop p50, 8 sessions, Codex | Linux x64, the change author's own load script | 15.4 s | 2.9 s | 5.3 times lower |  | our run log, 2026-12-14 |

**One owner of owed checks per checkout session (commit c8fa8056e9)** (branch, now in #1718). Gives each checkout session one owner of its owed checks, with a worker pool of up to 8, or the number of processors if fewer.

| F | What it measures | Machine | Before | After | Result | Notes | Source |
| --- | --- | --- | ---: | ---: | --- | --- | --- |
| F23 | file-local queue wait p95 | Linux x64, the change author's own load script | 7,589 ms | 0 ms | to 0 | 0 of 21 breaks unsteered | our run log, 2026-12-14 |
| F24 | Stop p50 | Linux x64, the change author's own load script | 7.8 s | 2.8 s | 2.8 times lower |  | our run log, 2026-12-14 |

**A time budget for the turn's end (commit f76ea3c3f1)** (branch, now in #1718).

| F | What it measures | Machine | Before | After | Result | Notes | Source |
| --- | --- | --- | ---: | ---: | --- | --- | --- |
| F25 | Stop max, 8 sessions, Claude Code | Linux x64, the change author's own load script | 2,974 ms | 225 ms | 13 times lower | Codex 2,067 to 202 ms; lost 0 | our run log, 2026-12-14 |

**Edit checks run outside the session's queue** (branch, now in #1718).

| F | What it measures | Machine | Before | After | Result | Notes | Source |
| --- | --- | --- | ---: | ---: | --- | --- | --- |
| F26 | Stop p95, 8 sessions | Linux x64, the change author's own load script | 3,137 ms | 473 ms | 6.6 times lower |  | our run log, 2026-12-14 |
| F27 | wait for the session's earlier open checks, p95 | Linux x64, the change author's own load script | 2,832 ms | 413 ms | 6.9 times lower |  | our run log, 2026-12-14 |
| F28 | hook p95, 1 session | Linux x64, the change author's own load script | 733 ms | 77 ms | 9.5 times lower |  | our run log, 2026-12-14 |

**#1302 prototype: the turn's end waits only for checks that can end in its wait (commit 15c671b4bb, never pushed)** (branch, now in #1718).

| F | What it measures | Machine | Before | After | Result | Notes | Source |
| --- | --- | --- | ---: | ---: | --- | --- | --- |
| F93 | turn end | not named in the source | 15.2 s | 0.11 s | 138 times lower | the source does not name the machine; #1302 is an issue the maintainers own | our run log, 2026-12-04 |

**#1302 deadline fix (commit 6bfd23094a)** (branch, now in #1718).

| F | What it measures | Machine | Before | After | Result | Notes | Source |
| --- | --- | --- | ---: | ---: | --- | --- | --- |
| F94 | time inside the engine to check one 30-line Python Write, 538 rules | Linux x64 server, 16 cores, shared with other work | 4,570 ms (4,570 to 4,623) | 4,546 ms (4,546 to 4,590) | 1% lower | no gain: the check's own cost; main 4,570 to 4,623, fix 4,546 to 4,590 | our run log, 2026-12-09 |

At eight sessions on the shared server, the turn's end fell from 15,272 to 477 ms at the median (F1) and from 15,412 to 9,147 ms at p95 (F2). On its author's script, the finding-delivery change cut never-steered planted breaks from 5 and 6 of 21 to 0, and steered all 21 at their first chance (F14 to F17). A daemon probe of an expired edit got its steer at the first Read in 3 of 3 runs, against 0 of 3 on main (F11).

Two figures got worse. With one session, the turn's end rose from 2,254 to 2,822 ms (F5); a follow-up commit works on it. The Edit hook on a quiet Windows machine moved from 369.13 to 372.65 ms (F13), which the source reads as no change. And the file-local queue wait p95 at eight sessions is still 8,237 ms (F4), against a 500 ms target.

At its own pairing on the shared server, the lost-checks change read 0 of 21 unsteered on both main and the change (F6), so that run shows no steer gain for it; the measured steer gain comes from the finding-delivery change on its author's script. No change in this group has run on Windows under load.

### #1302: where a Python check's time goes

The #1302 deadline fix gave no gain (F94): the check's own cost is the wait. On 9 December, on the shared Linux server, we timed the check of one 30-line Python write against growing sets of the Python pack's rules, on main and with the deadline fix. Six samples ran across both; each cell gives the lowest and highest.

| Rules | Which rules | Check of the edit | Write to steer | First check after a start | Check of an unchanged file | Daemon memory |
| ---: | --- | --- | --- | --- | --- | --- |
| 1 | the eval rule alone | 65 to 109 ms | 279 to 344 ms | 565 to 605 ms | 32 to 77 ms | 159 to 217 MB |
| 50 | with Bandit's defaults | 186 to 211 ms | 390 to 488 ms | 1,657 to 1,752 ms | 89 to 130 ms | 222 to 250 MB |
| 489 | with Ruff's defaults | 4,417 to 4,502 ms | 5,133 to 5,216 ms | 14,262 to 14,542 ms | 1,466 to 1,523 ms | 688 to 713 MB |
| 538 | every rule of the pack | 4,547 to 4,623 ms | 5,165 to 5,216 ms | 14,535 to 14,797 ms | 1,515 to 1,563 ms | 723 to 735 MB |

The time from a write to its steer, main against the deadline fix, by run and scenario, from the same day. Each cell is the median over the edits named; the scenario names are the run's own. The run left out 10 more rows: above the machine's load ceiling, a load ceiling not proved, or a profiling run.

| Run | Rules | Scenario | Checkouts | Pack | Main | Deadline fix |
| --- | --- | --- | ---: | --- | --- | --- |
| matrix run | all | write | 1 | python@0.2.1 | 5,198 ms (3 edits) | 5,215 ms (3 edits) |
| matrix run | default | holder-js-ts | 4 | javascript@0.2.1 | 3,447 ms (3 edits) | 3,458 ms (3 edits) |
| matrix run | default | holder-python | 4 | python@0.2.1 | 52,805 ms (3 edits) | 53,268 ms (3 edits) |
| matrix run | default | js-ts | 1 | javascript@0.2.1 | 4,412 ms (3 edits) | 4,403 ms (3 edits) |
| matrix run | default | js-ts | 4 | javascript@0.2.1 | 14,173 ms (12 edits) | 14,233 ms (12 edits) |
| matrix run | default | python | 1 | python@0.2.1 | 54,662 ms (3 edits) | 54,943 ms (3 edits) |
| matrix run | default | python | 4 | python@0.2.1 | 189,390 ms (8 edits) | left out: above load ceiling |
| write pair | all | write | 1 | python@0.2.1 | 5,176 ms (3 edits) | 5,200 ms (3 edits) |
| rule groups | all-bandit.txt | write | 1 | python@0.2.1 | 411 ms (3 edits) | 436 ms (3 edits) |
| rule groups | all-ruff.txt | write | 1 | python@0.2.1 | 5,155 ms (3 edits) | 5,193 ms (3 edits) |
| rule groups | b307.txt | write | 1 | python@0.2.1 | 309 ms (3 edits) | 328 ms (3 edits) |

## 11. Catalog and sessions: read only what changed

*Does the daemon read only what changed, instead of re-reading every rule file and every checkout at each hook?*

On main, a refresh of the catalog re-reads every rule file and resolves every worktree, and the daemon re-reads missing source texts at every event. On the laptop on 15 December, its main thread spent 54.5% of a 30-second sample in the catalog's worktree refresh. This group keeps a stamp of what the catalog last read and reads only what changed, stops re-reading missing source texts, speeds up the lookup of the checkout that owns a file, starts a session's file watch before its first walk (#1665), drops a removed worktree from its session, and makes a first start's first check wait for its rules (#623).

Pull request: #1715. The catalog change's plan is described in #1684.

We measured mostly on Linux: the catalog change on the shared 16-core server at 1, 4 and 8 sessions and with 20, 200 and 400 checkouts; three other changes on their authors' own script; the session-watch and removed-worktree changes on Windows 11 and Linux.

**A stamp on the catalog: the daemon stops re-reading every rule file at each hook** (branch, now in #1715).

| F | What it measures | Machine | Before | After | Result | Notes | Source |
| --- | --- | --- | ---: | ---: | --- | --- | --- |
| F29 | catalog share of busy daemon time | Linux x64, the change author's own load script | 53.9% | 0.2% | 270 times lower |  | our run log, 2026-12-14 |
| F30 | daemon CPU per hook, 200 checkouts | Linux x64, the change author's own load script | 37.9 ms | 12.1 ms | 3.1 times lower |  | our run log, 2026-12-14 |
| F31 | hook p95 | Linux x64, the change author's own load script | 240.6 ms | 68.9 ms | 3.5 times lower |  | our run log, 2026-12-14 |
| F32 | growth of CPU per hook, 400 against 20 checkouts | Linux x64, the change author's own load script | 13.4% | -0.2% | to below 0 |  | our run log, 2026-12-14 |

**The catalog reads only what changed** (branch, now in #1715). The daemon stops re-reading every rule file at each hook.

| F | What it measures | Machine | Before | After | Result | Notes | Source |
| --- | --- | --- | ---: | ---: | --- | --- | --- |
| F33 | catalog share of busy daemon time, 4 sessions | Linux x64 server, 16 cores, shared with other work | 49.95% | 1.84% | 27 times lower | commit 90b9ad4d7a; same 16 findings | our run log, 2026-12-14 |
| F34 | daemon CPU per hook, 4 sessions | Linux x64 server, 16 cores, shared with other work | 80.0 ms | 60.5 ms | 24% lower |  | our run log, 2026-12-14 |
| F35 | PreToolUse p95, 4 sessions | Linux x64 server, 16 cores, shared with other work | 321 ms | 284 ms | 12% lower |  | our run log, 2026-12-14 |
| F36 | catalog share of busy daemon time, 8 sessions | Linux x64 server, 16 cores, shared with other work | 52.48% | 5.98% | 8.8 times lower | commit 5dd4d7a88f; 4 sessions 47.69 to 5.31% | our run log, 2026-12-14 |
| F37 | catalog share of busy daemon time, 1 session, 20 checkouts | Linux x64 server, 16 cores, shared with other work | 39.88% | 1.95% | 20 times lower |  | our run log, 2026-12-14 |
| F38 | daemon CPU per hook, 8 sessions | Linux x64 server, 16 cores, shared with other work | 72.6 ms | 43.2 ms | 40% lower | 4 sessions 86.6 to 70.3 ms | the change's pull request description, 2026-12-15 |
| F39 | PreToolUse p50, 8 sessions | Linux x64 server, 16 cores, shared with other work | 301 ms | 273 ms | 9% lower | p95 565 to 367 ms; 4 sessions p50 260 to 219, p95 465 to 352; hook p95 over 15 s on both sides (Stop), no p95 gain claimed | the change's pull request description, 2026-12-15 |
| F40 | daemon CPU per hook, 1 session, 200 checkouts | Linux x64 server, 16 cores, shared, load 10 to 13 | 212.8 ms | 195.6 ms | 8% lower | 20 checkouts 207.7 to 193.0; 400: 215.3 to 194.1 | our run log, 2026-12-15 |
| F41 | catalog share of busy thread, 1 session, 200 checkouts | Linux x64 server, 16 cores, shared, load 10 to 13 | 42.26% | 2.03% | 21 times lower | 20 checkouts 43.96 to 2.19; 400: 39.42 to 2.23 | our run log, 2026-12-15 |
| F42 | hook p50, 1 session, 200 checkouts | Linux x64 server, 16 cores, shared, load 10 to 13 | 468 ms | 298 ms | 36% lower | 20 checkouts 367 to 292; 400: 358 to 340; turn-end p95 near 15.3 s on both (lost checks) | our run log, 2026-12-15 |
| F43 | daemon CPU per hook, 200 checkouts, head run first | Linux x64 server, 16 cores, shared with other work | 240 ms | 201 ms | 16% lower | commit 3e0b25569b; 20 checkouts 230 to 184; 400: 182 to 179 | our run log, 2026-12-15 |

**Missing source texts are not re-read at every event** (branch, now in #1715).

| F | What it measures | Machine | Before | After | Result | Notes | Source |
| --- | --- | --- | ---: | ---: | --- | --- | --- |
| F44 | share of all daemon samples in the four code paths that re-read missing source texts | Linux x64, the change author's own load script | 26.7% | 0.49% | 54 times lower |  | our run log, 2026-12-14 |
| F45 | daemon CPU per hook, 200 checkouts | Linux x64, the change author's own load script | 1,218.5 ms | 14.9 ms | 82 times lower |  | our run log, 2026-12-14 |
| F46 | hook p95, 1 session | Linux x64, the change author's own load script | 266.6 ms | 79.4 ms | 3.4 times lower |  | our run log, 2026-12-14 |

**A faster lookup of the checkout that owns a file** (branch, now in #1715).

| F | What it measures | Machine | Before | After | Result | Notes | Source |
| --- | --- | --- | ---: | ---: | --- | --- | --- |
| F47 | hook p95, 8 sessions | Linux x64, the change author's own load script | 3,441 ms | 109 ms | 32 times lower |  | our run log, 2026-12-14 |

**A session's watch starts before its first walk (#1665)** (branch, now in #1715).

| F | What it measures | Machine | Before | After | Result | Notes | Source |
| --- | --- | --- | ---: | ---: | --- | --- | --- |
| F72 | first shell result handling | Windows 11 x64 | 271.6 ms | 48.5 ms | 5.6 times lower | measured at commit b0c429aeed, not sent as built; folder opens 52 to 0 | our run log, 2026-12-11 |
| F73 | sessions listing all five folders again at the first shell result, of 10 | Linux x64 and Windows 11 x64 | 10 sessions | 0 sessions | to 0 |  | the change's pull request description, 2026-12-14 |

**A removed worktree leaves its session** (branch, now in #1715).

| F | What it measures | Machine | Before | After | Result | Notes | Source |
| --- | --- | --- | ---: | ---: | --- | --- | --- |
| F77 | rule workspaces kept after 99 of 100 worktrees removed | Linux x64 | 101 workspaces | 2 workspaces | 50 times lower | workspace-map bytes 1,014,688 to 36,688; worktree catalog 231,584 to 5,672; Git reader roots 100 to 1 | our run log, 2026-12-11 |
| F78 | daemon resident memory (RSS) | Windows 11 x64 | 373.4 MiB | 309.1 MiB | 17% lower | Linux 417.8 to 383.0 MiB | our run log, 2026-12-11 |
| F79 | linked folder lookups per shell result, third turn | Linux x64 | 4 lookups | 2 lookups | 2.0 times lower | commit 08d7e02b3a; main 4,4,4, fix 4,2,2 | our run log, 2026-12-14 |

**A first start's first check waits for its rules (fixes #623, commit 7548fbe8e3)** (branch, now in #1715).

| F | What it measures | Machine | Before | After | Result | Notes | Source |
| --- | --- | --- | ---: | ---: | --- | --- | --- |
| F92 | steer after a Write | not named in the source | 1.7 s (1.7 to 2.2) | 0.72 s | 2.4 times lower | main 1.7 to 2.2 s in 3 of 3; not opened as a pull request: testing found a regression in its own approach | our run log, 2026-12-05 |

The catalog's share of the daemon's busy time fell from about half to between 2 and 6 percent at every session count tried (F29, F33, F36, F37, F41). Hook p95 at eight sessions fell from 3,441 to 109 ms with the faster owner lookup (F47). The daemon's CPU per hook at 200 checkouts fell from 1,218.5 to 14.9 ms once missing source texts stop being re-read (F45). On Windows, the handling of a session's first shell result fell from 271.6 to 48.5 ms (F72), and in the removed-worktree test the daemon's resident memory fell from 373.4 to 309.1 MiB (F78).

Why it matters for other sessions: on 9 December, on Linux, a forced worktree walk that built a rule catalog on the daemon's main thread raised another session's hook median from 14.3 to 28.0 ms with 1 rule, and from 20.0 to 66.9 ms with 539 rules (issue #1535).

Not shown yet: the turn-end p95 stays near 15.3 s on both sides in the catalog runs (F42), because that wait is the lost checks of section 10. Hook p95 at 8 sessions was over 15 s on both sides, so the change claims no p95 gain there (F39). The catalog change's own description lists what did not run at its commit: the whole test suite, the 200- and 400-checkout measure, and 30 runs per system of each new file.

## 12. Rule engine: prepare rule packs off the edit's path

*Can the rule engine prepare rule packs and file lists once, off the path of the agent's edit?*

On main, a Python session's first edit is never steered: preparing the Python pack's program takes the check past its 60-second deadline (gap 1 in section 17, #1681). On Windows, with the Node pack's defaults, a turn that ends right after an edit waits 1.4 to 1.8 s, because seven rules that read the same files each build their own file list (#1659). This group shares one file list per batch of rules (#1659), prepares a pack before the session needs it (#1681), and carries the engine-checks change for #1679 and #1146, which our list of gaps ties to how often main's CI is green (gap 20).

Pull request: #1717.

#1659's fix was timed on Windows 11 in six pairs and on Linux. An earlier engine commit, dd494c9dc9, was timed on a Linux test machine at eight sessions and in a short Windows smoke run.

**Rules in one batch share one file list (fixes #1659)** (branch, now in #1717). Rules that match the same files share one file list per batch; measured at the turn's end with Node pack 0.2.0.

| F | What it measures | Machine | Before | After | Result | Notes | Source |
| --- | --- | --- | ---: | ---: | --- | --- | --- |
| F48 | Stop median after a one-line edit, Node pack 0.2.0 | Windows 11 x64 | 1,475.5 ms | 880.5 ms | 40% lower | commit 0b083b5954, six pairs; 380.5 ms above the 500 ms bar | our run log, 2026-12-13 |
| F49 | pairs with an overlapping call over 1 s, of 6 | Windows 11 x64 | 6 pairs | 0 pairs | to 0 |  | our run log, 2026-12-13 |
| F50 | Stop median | Linux x64 | 183 ms | 183 ms | no change | an earlier reading on a loaded shared Linux server showed a 20.5 ms rise | the change's pull request description, 2026-12-13 |

**Rule engine: policy re-reads, the file listing and serial slots (commit dd494c9dc9)** (branch, now in #1717). Works on three costs in the rule engine: re-reading policies, listing files, and slots that run checks one after another.

| F | What it measures | Machine | Before | After | Result | Notes | Source |
| --- | --- | --- | ---: | ---: | --- | --- | --- |
| F51 | Stop p95, 8 sessions | Linux test machine | 3,030.4 ms | 121.7 ms | 25 times lower | its incremental file list drops findings when a second writer edits the same files; that commit goes into no pull request | our run log, 2026-12-13 |
| F52 | hook p95 in the author's test T4, 8 sessions | Linux test machine | 1,536.9 ms | 138.8 ms | 11 times lower | median 59.6 to 38.3 ms | our run log, 2026-12-13 |
| F53 | first edit in the author's test T3 | Linux test machine | 1,530.4 ms | 52.6 ms | 29 times lower |  | our run log, 2026-12-13 |
| F54 | Edit and Write p95 in the author's test T3 | Linux test machine | 339.1 ms | 149.4 ms | 2.3 times lower | target 60 ms, not met | our run log, 2026-12-13 |
| F55 | the author's test T2 | Linux test machine | 300.2 ms | 145.8 ms | 2.1 times lower | target 80 ms, not met | our run log, 2026-12-13 |
| F56 | hook median in a short smoke run | Windows 11 test machine | 173.5 ms | 145.9 ms | 16% lower |  | our run log, 2026-12-13 |

#1659's fix cut the Windows turn end after a one-line edit from 1,475.5 to 880.5 ms (F48), still 380.5 ms above our 500 ms bar, and removed every overlapping call over 1 s (F49). On Linux it changed nothing at 183 ms (F50).

Read F51 to F56 with care. They were measured at commit dd494c9dc9, whose incremental file list drops findings when a second writer edits the same files. That part goes into no pull request, so these figures overstate what #1717 will show until it is measured on its own.

Not shown yet: the pack-prep change for #1681 has no measured commit. Its test expects the three findings a Python session's first edit should get, and 0.2.7's steer in about 6 s is the figure to meet. The engine-checks change has no figure.

## 13. Storage: Rerail's own files survive damage and keep no secrets

*Do Rerail's own files survive damage, and do they keep no secrets?*

Pull request: #1714. It carries three changes. None has a before-and-after figure yet:

| Change | What a user loses today | What the change does | Gap |
| --- | --- | --- | --- |
| status-db (#1210, then #1236) | When one page of rerail.sqlite is damaged, every hook event in that checkout fails and is lost, while `rerail status` exits 0 and says the daemon runs; daemon.log names nothing. | A damaged page costs only its own reads; status names the file, exits non-zero and gives steps that keep the original. | 7 |
| ledger (#1420, then #1407) | A power cut right after a hook rewrites held steers loses them (#1407). | One sync before the rename. | 9 |
| scrub (#1271, then #1293, #1292 and #1421) | `rerail scrub` exits 1 on every run and leaves secrets behind: one event copy it cannot decode stops the whole scrub, and file-manager copies, joined ledger lines and hook-failure reasons keep their secrets. | Fixes #1271, then #1293, #1292 and #1421. | 23 |

The one figure in the sources is a cost: the ledger's extra sync adds 4.4 and 5.5 ms to the hook median on two Linux machines. How often a database page is damaged on a user's machine is not read.

## 14. Git: Git's answers and Windows paths agree with Git

*Do Rerail's answers about Git, and its Windows paths, agree with Git's own?*

When Git gives no answer, the outer checkout's rules can steer the agent on a submodule's files (#1158), or tell the agent to fix the person's own uncommitted code (#1135). This group makes Rerail find Git's common folder the way Git does (fixes #1603), handles a Git that gives no answer (#1136, #1137, #1158), and makes the Windows file observer's paths agree with Git's.

Pull request: #1713.

**Rerail finds Git's common folder the way Git does (fixes #1603)** (branch, now in #1713). Gives Git's folder rules one owner in Rerail's code.

| F | What it measures | Machine | Before | After | Result | Notes | Source |
| --- | --- | --- | ---: | ---: | --- | --- | --- |
| F89 | walk over 300 nested repositories, per pass | Linux x64 server, 16 cores, shared with other work | 0.05 ms | 5.72 ms | 114 times higher, worse | a cost the fix adds; commit c67db447d7 (earlier commit 28 ms); 6.84 and 4.53 ms in two more passes | our run log, 2026-12-15 |

The one figure is a cost the #1603 fix adds: a walk over 300 nested repositories takes 5.72 ms per pass instead of 0.05 ms (F89), with 6.84 and 4.53 ms in two more passes; an earlier commit took 28 ms. Our sources do not say what the #1603 fix or the Windows path change does for a user in time or steers, and the git-no-answer change has no figure. Each case it handles needs Git to fail, a race or a crash; how often that happens is not read.

## 15. Changes already merged

*What did our merged pull requests change in the figures?*

These 16 figures come from 12 of our 71 merged pull requests, all on Rerail's main branch now. They show the size of the gains already in.

**#1622: Hooks: skip session file work when the daemon answers an idle tool call** (merged pull request). An idle hook touches no session file.

| F | What it measures | Machine | Before | After | Result | Notes | Source |
| --- | --- | --- | ---: | ---: | --- | --- | --- |
| F65 | session lock writes per idle hook | Linux x64 | 2 writes | 0 writes | to 0 | lock removals 2 to 0 | the change's pull request description, 2026-12-11 |

**#1611: Hooks: skip daemon record reads when no untaken event is listed** (merged pull request). A hook reads an untaken event only when there is one.

| F | What it measures | Machine | Before | After | Result | Notes | Source |
| --- | --- | --- | ---: | ---: | --- | --- | --- |
| F66 | daemon.json reads per hook | Linux x64 and Windows 11 x64 | 4 reads | 2 reads | 2.0 times lower | watch-marker reads 2 to 0 | the change's pull request description, 2026-12-14 |

**#1637: Claude Code status: skip finished sessions without files** (merged pull request).

| F | What it measures | Machine | Before | After | Result | Notes | Source |
| --- | --- | --- | ---: | ---: | --- | --- | --- |
| F74 | status pass event-loop delay median | Windows 11 x64 | 19.6 ms | 7.1 ms | 2.8 times lower | p90 23.0 to 9.8; Linux 12.9 to 3.4 | our run log, 2026-12-11 |
| F75 | status lookup median | Windows 11 x64 | 10.8 ms | 0.8 ms | 14 times lower | pass 52.4 to 45.0 ms; Linux lookup 8.7 to 1.0, pass 30.6 to 16.5 | our run log, 2026-12-11 |
| F76 | rows returned from 10,007 sessions | Linux x64 and Windows 11 x64 | 2,807 rows | 7 rows | 401 times lower |  | the change's pull request description, 2026-12-14 |

**#1664: Rule checks: keep fewer old results in memory across edits** (merged pull request). A rule worker reuses its output folders.

| F | What it measures | Machine | Before | After | Result | Notes | Source |
| --- | --- | --- | ---: | ---: | --- | --- | --- |
| F80 | stacks kept after 6 of 7 output folders retire | Linux x64 and Windows 11 x64 | 13 stacks | 1 stacks | 13 times lower | written paths 13 to 1 | the change's pull request description, 2026-12-14 |

**#1663: Daemon: keep fewer files open when you use many checkouts** (merged pull request). The daemon shares one database connection across checkouts.

| F | What it measures | Machine | Before | After | Result | Notes | Source |
| --- | --- | --- | ---: | ---: | --- | --- | --- |
| F81 | open database handles after 20 sessions | Linux x64 | 215 handles | 17 handles | 13 times lower | Windows 313 to 16 | the change's pull request description, 2026-12-14 |
| F82 | daemon resident memory after 20 sessions | Windows 11 x64 | 238.27 MiB | 191.99 MiB | 19% lower | Linux 362.51 to 323.64 MiB | the change's pull request description, 2026-12-14 |

**#1606: Daemon: use less memory for active linked worktrees** (merged pull request). Active checkouts share a file's path and digest.

| F | What it measures | Machine | Before | After | Result | Notes | Source |
| --- | --- | --- | ---: | ---: | --- | --- | --- |
| F83 | daemon heap median, 16 linked checkouts, 1 session | Linux x64, load 10 to 21 | 158.5 MiB | 104.2 MiB | 34% lower | session per checkout 163.7 to 110.2 MiB; duplicate path and digest bytes 1,440,000 to 0 | the change's pull request description, 2026-12-11 |
| F84 | first visited walk median, 4 linked checkouts | Linux test machine | 424.6 ms | 371.2 ms | 13% lower | 1 linked checkout 548.1 to 519.9 ms | our run log, 2026-12-10 |

**#1572: Daemon: keep relative file paths without their checkout prefixes** (merged pull request). A kept path holds only its own text.

| F | What it measures | Machine | Before | After | Result | Notes | Source |
| --- | --- | --- | ---: | ---: | --- | --- | --- |
| F85 | daemon heap, 4 linked checkouts of 10,000 files | not named in the source | 76.5 MiB | 68.0 MiB | 11% lower | 1 linked checkout 55.3 to 52.7 MiB; the source does not name the machine | our run log, 2026-12-10 |

**#1602: Daemon: a removed worktree no longer starts Git twice a second** (merged pull request). A removed worktree is asked about once.

| F | What it measures | Machine | Before | After | Result | Notes | Source |
| --- | --- | --- | ---: | ---: | --- | --- | --- |
| F86 | Git starts in 90 s after worktree removal | Linux x64 | 1,392 starts (1,392 to 1,408) | 0 starts | to 0 | three samples at main 1,392, 1,408, 1,408, each 0 with the fix; the cause of the laptop's stalls of 10 and 11 December | our run log, 2026-12-11 |

**#1662: Rule checks: reuse compiled file patterns across rules** (merged pull request).

| F | What it measures | Machine | Before | After | Result | Notes | Source |
| --- | --- | --- | ---: | ---: | --- | --- | --- |
| F87 | pattern expressions built for one Edit | Linux x64 | 982 expressions | 14 expressions | 70 times lower | Windows 988 to 14 | the change's pull request description, 2026-12-13 |

**#1635: Linked worktrees: scans and resumed sessions wait less on the Git folder lookup** (merged pull request). Linked worktrees: one commondir read per nested scan.

| F | What it measures | Machine | Before | After | Result | Notes | Source |
| --- | --- | --- | ---: | ---: | --- | --- | --- |
| F88 | commondir reads per nested scan | Linux x64 and Windows 11 x64 | 2 reads | 1 reads | 2.0 times lower |  | the change's pull request description, 2026-12-14 |

**#1448: MCP: The TypeScript SDK client has less to compile when listing tools** (merged pull request). Tool answers declare the rule parts open.

| F | What it measures | Machine | Before | After | Result | Notes | Source |
| --- | --- | --- | ---: | ---: | --- | --- | --- |
| F90 | SDK client CPU, second tools listing | Linux x64 (i5-14400) | 1,116.86 ms | 47.483 ms | 24 times lower | first listing 1,622.871 to 1,360.709 ms; an earlier commit read 1,696 to 763 ms at rest | the change's pull request description, 2026-12-10 |

**#1491: CI: refresh the unit test timing table and fix its generator** (merged pull request). The unit shard times table matches today's tests.

| F | What it measures | Machine | Before | After | Result | Notes | Source |
| --- | --- | --- | ---: | ---: | --- | --- | --- |
| F91 | first unit shard's extra weight, Windows | GitHub CI runners | 442.6 s | 286.0 s | 35% lower | Linux 202.6 to 149.1 s | our run log, 2026-12-09 |

One more merged change has a single reading: #1539 (merged 9 December). The daemon restart test under load failed 120 of 120 forced rounds on main, beside 132 test files on Windows 11; with each raw request on its own connection, it failed 0 of 120.

## 16. Combined builds 29 and 30

*What did our combined patches do on Windows before they went on the laptop?*

A combined build is Rerail's main branch with our patches applied, built for the laptop of section 3. These figures measure our combined patches, not any one pull request. Build 29 was main e973b03dc9 with build 28's patches and four of our fixes; we measured it and never installed it. Build 30 is main of 12 December with build 28's patches and seven of our fixes; it has served on the laptop since 12 December 20:34.

**Build 29: main e973b03dc9 with build 28's patches and four of our fixes** (combined build, our combined patches, not a pull request).

| F | What it measures | Machine | Before | After | Result | Notes | Source |
| --- | --- | --- | ---: | ---: | --- | --- | --- |
| F95 | hook median | quiet Windows 11 test machine, 20 min, 17 repositories | 92 ms | 119 ms | 29% higher, worse | worse; p95 188 to 224; never installed | our run log, 2026-12-03 |
| F96 | daemon working set at the end | quiet Windows 11 test machine, 20 min | 731 MB | 510 MB | 30% lower |  | our run log, 2026-12-03 |
| F97 | session start in a linked worktree, 50 worktrees | quiet Windows 11 test machine | 235 ms | 337 ms | 43% higher, worse | worse; 10 worktrees 239 to 309 | our run log, 2026-12-03 |
| F98 | daemon CPU mean under the load test | Windows 11 x64 | 45% of a core | 14% of a core | 3.2 times lower | build 28's 10-minute run of 3 Dec against build 29's 20-minute run; busiest minute 57 to 21; heap +30.6 to +1.3 MB a minute; 19 of 32 turn ends waited about 15 s at build 29 | our run log, 2026-12-04 |

**Build 30: main of 12 December with build 28's patches and seven of our fixes** (combined build, our combined patches, not a pull request).

| F | What it measures | Machine | Before | After | Result | Notes | Source |
| --- | --- | --- | ---: | ---: | --- | --- | --- |
| F99 | all hooks median | Windows 11 test machine, five 50-minute pairs | 117 ms | 106 ms | 9% lower | p95 290 to 268; installed on the laptop 12 Dec 20:34 | our run log, 2026-12-12 |
| F100 | SessionStart p95 | Windows 11 test machine, five 50-minute pairs | 4,203 ms | 374 ms | 11 times lower | median 199.5 to 148.5 | our run log, 2026-12-12 |
| F101 | daemon peak memory | Windows 11 test machine, five 50-minute pairs | 900 MiB | 598 MiB | 34% lower | host CPU 6.4 to 18.5% against 3.7 to 5.5% | our run log, 2026-12-12 |
| F102 | SessionEnd median | Windows 11 test machine, five 50-minute pairs | 104 ms | 172 ms | 65% higher, worse | worse; p95 178 to 194 | our run log, 2026-12-12 |
| F105 | laptop daemon working set, highest in an hour | the laptop (Windows 11) | 5,213 MB | 1,087 MB | 4.8 times lower | build 28's afternoon hours against build 30's first whole hour; hooks at 8 s or more 2 to 52 an hour against 0 | our run log, 2026-12-12 |

**Build 30 with Node pack 0.2.0** (combined build, our combined patches, not a pull request).

| F | What it measures | Machine | Before | After | Result | Notes | Source |
| --- | --- | --- | ---: | ---: | --- | --- | --- |
| F103 | Stop median | Windows 11 test machine, six 600-second pairs | 154 ms | 1,423 ms | 9.2 times higher, worse | worse; p95 363 to 1,783; all 36 Stops over 1 s; the cause is #1659 | our run log, 2026-12-12 |
| F104 | overlapping PreToolUse over 1 s, of 36 | Windows 11 test machine, six 600-second pairs | 0 calls | 35 calls | from 0, worse |  | our run log, 2026-12-12 |

Build 30 cut the slowest session starts (SessionStart p95 from 4,203 to 374 ms, F100) and the daemon's memory (peak from 900 to 598 MiB, F101; on the laptop, the highest working set in an hour fell from 5,213 to 1,087 MB, F105). Five figures got worse. Build 30's SessionEnd median rose from 104 to 172 ms (F102). With Node pack 0.2.0, its Stop median rose from 154 to 1,423 ms, and 35 of 36 PreToolUse calls that overlapped a Stop took over 1 s, against 0 before (F103, F104); #1659 is the cause, and section 12's engine group fixes it. Build 29's hook median rose from 92 to 119 ms, and its session start in a linked worktree from 235 to 337 ms (F95, F97).

On 9 December, on Linux, the turn-end hook after three warm writes with the same four packs took 7,895 and 8,013 ms on the published 0.2.5, and 152 and 266 ms on build 28 (issue #1302).

## 17. What is still open

*Which gaps remain between Rerail today and our criteria, and which pull request works on each?*

We rank 23 gaps by what a user loses: lost steers first, then hooks that block, then cost, then privacy. Each gap names its state on 15 December (in flight, waiting on a maintainer, not started, or no change named), who must act next, the criterion it belongs to, and the change that works on it. Since 16 December the six pull requests of sections 9 to 14 carry the work that was in flight; the change column says which.

> **Chart, in words.** Seven gaps whose text gives both a current figure and a target, each drawn as a bar from the target to how many times the target the figure is now, on a logarithmic scale. Colour is the gap's main state. The laptop's hourly medians run 1.8 to 5.8 times our amber level; the load p95 is 1.3 times its limit under Claude Code and 1.7 times under Codex; a busy machine's first hook 3.5 to 4.5 times its 2 s level; a hook process start 25.6 times the 11 ms that posted hooks reached; the laptop's memory 1.3 to 1.8 times its green level; main's CI green 1.5 times short of 95%; and CI's p90 1.3 times its level, with the slowest shard 6.9 to 16.9 times over.

| # | Gap | Kind of loss | State on 15 December | Waits on | Criterion | Change, and the pull request that carries it | Expected gain |
| ---: | --- | --- | --- | --- | --- | --- | --- |
| 1 | A Python session's first edit is never steered on main and 0.3.0; 0.2.7 steers it in about 6 s | lost steers | in flight | us | 1 and 4 | The pack-prep change (#1681 with #1659): take the preparation of the pack's program off the edit's deadline in the rule engine. Pull request: #1717. | Its test expects the three findings and no budget failure on a new worker's first check; 0.2.7's 6 s is the figure to meet. No commit measured yet. |
| 2 | Under load, 0 of 21 planted breaks steered in the edit's own answer; 6 and 4 of 21 never | lost steers | in flight; waiting on a maintainer | us, a maintainer | 1 | The lost-checks change (commit c903049fc2), with the catalog change (commit a3fa00b302; its plan is in #1684). Pull request: #1718, #1715. | On Linux, on its author's script, the finding-delivery change took never-steered breaks from 5 and 6 of 21 to 0, each steered at its first chance. Daemon probe: the expired edit steered at the first Read in 3 of 3 runs with the change, 0 of 3 on main. Still missed on the shared Linux server: the file-local queue wait p95 (8,237 ms against 500) and the turn end at one session (2,822 ms against main's 2,254). |
| 3 | No Antigravity support: 0 of 8 criteria | lost steers | waiting on a maintainer; not started | a maintainer, us | all 8, Antigravity | #1658: a sixth host modelled on Cursor's, reading write_to_file, replace_file_content, multi_replace_file_content and run_command, with set-up writing .agents/hooks.json. Pull request: none of the six. | None measured. A signed-in CLI probe on 13 December, with a stand-in plugin and no Rerail, delivered text to the agent on all four steering channels and at SessionStart. |
| 4 | 39 pack rules wait for pack releases; 7 Node rules run on Log | lost steers | waiting on a maintainer; in flight; not started | a maintainer, us | 2 | The packs' 0.3.0 versions (the maintainers'); the pack-prep change for #1659, which lets the Node rules leave Log; the node-pack-size change (#1656): name the skipped pack and `rerail packs update`. Pull request: #1717. | None given. |
| 5 | Codex: a cmd.exe copy goes unsteered; 0 of 16 Codex checks met | lost steers | waiting on a maintainer | a maintainer | 4, Codex | #1452's plan: date a copy's write by the walk, not by the times the copy kept. #1455: record a native child as its own agent. Pull request: none of the six. | None given. |
| 6 | A shell write made while the daemon is down is never checked | lost steers | no change named | us | 4 and 7 | None open: the tracker closed #1563 as not planned on 10 December, with no comment. Pull request: none of the six. | None given. |
| 7 | A damaged database page fails every hook event of its checkout | lost steers | in flight | us | 3 | The status-db change (#1210, then #1236): a damaged page costs only its own reads; status names the file, exits non-zero and gives steps that keep the original. Pull request: #1714. | None given. |
| 8 | A file a session stops ignoring stays unchecked until every session ends | lost steers | not started | us | not named | The gitignore change (#594): each walk opens a new matcher when one of the three ignore sources changed. Pull request: none of the six. | None given. |
| 9 | Steers for text the agent did not write; held steers lost on a crash | lost or wrong steers | in flight; waiting on a maintainer | us, a maintainer | not named | The git-no-answer change (#1136, #1137, #1158); the ledger change (#1420, then #1407: one sync before the rename, 4.4 and 5.5 ms on the hook median of two Linux machines); #1135 and #1474 held. Pull request: #1713, #1714. | None given. |
| 10 | Laptop hours: medians 530 to 1,734 ms against 300 ms amber; p95 2,270 to 3,762 ms | hooks that block | in flight; waiting on a maintainer | us, a maintainer | 3 | The catalog change (its plan is in #1684) for the worktree refresh; #1641 for the hook processes' own start; then a combined build with both. The queued changes for source re-reads, session queues and the turn-end budget. Pull request: #1715, #1716, #1718. | Catalog: its share of the daemon's time from near 40% to 2%; CPU per hook 207.7 to 193.0 ms at 20 checkouts. #1641: no figure in the sources read. |
| 11 | Load p95 819 ms against 617 (Claude Code), 1,557 against 892 (Codex) | hooks that block | in flight; waiting on a maintainer | us, a maintainer | 1 | The lost-checks change (the turn-end wait), the catalog change (#1684), #1641, and the changes queued behind lost-checks. Pull request: #1718, #1715, #1716. | Shared Linux server at 8 sessions, lost-checks change: turn end p50 15,272 to 477 ms and p95 15,412 to 9,147 ms; file-local queue wait p50 7,007 to 1,194 ms and p95 13,228 to 8,237 ms. The owner-lookup change on its author's script: hook p95 at 8 sessions 3,441 to 109 ms. |
| 12 | Git past its 10 s limit: session start lost in 10 of 10 runs | hooks that block | not started | us | 3 | The git-wait change (#1207, #1215): keep an unanswered placement as not placed yet and ask Git again off the main thread; a start check that got no answer hands the event to the daemon. Pull request: none of the six. | None given. |
| 13 | Windows Stop waits 1.4 to 1.8 s with the Node pack's defaults | hooks that block | in flight; waiting on a maintainer | us, a maintainer | 2 | The pack-prep change (#1659 with #1681): build the file listing once per batch of rules. Pull request: #1717. | #1659's earlier engine change: Windows Stop after a one-line edit 1,475.5 to 880.5 ms (six pairs, 13 December). An engine change's incremental file list on Linux: eight sessions' Stop p95 3,030.4 to 121.7 ms, but it dropped findings with a second writer. |
| 14 | A session's first hook waits about 2 s idle, 7 to 9 s on a busy machine | hooks that block | not started | us | not named | The daemon-start-stop change (#994, #689), built on commit 4949d79ddb: the daemon loads as one bundle and its SQLite check runs inside it. Pull request: #1716. | On Windows 11 the first hook 0.6 s faster idle and 2.6 s faster under load, with the same answers. |
| 15 | Each tool call starts Node: 282 ms at the median against 11 ms posted | hooks that block | not started; waiting on a maintainer | a maintainer, us | not named | The hook-process change (#1124, #745): a small hook entry first, then posted hooks under an opt-in. Pull request: none of the six. | #745's Linux replay: 282 to 11 ms a call at the median with posted hooks. |
| 16 | Codex hooks cost 522 ms at the median; the daemon's share is 16 ms | hooks that block | no change named | us | 3 | None yet: run 3 placed most of the gap before Node, in Codex's own launch. Pull request: none of the six. | None given. |
| 17 | After a restart, large checkouts rehash every file for minutes | hooks that block | waiting on a maintainer | a maintainer | 3 | #611's plan: keep each walked file's stamp and digest across restarts, in an account-only folder. Pull request: none of the six. | None given; its new test expects 0 of 3 unchanged sources opened after a restart. |
| 18 | Start checks grow with worktrees: 0.14 to 0.70 ms a call at 10 to 300 | hooks that block | not started; waiting on a maintainer | us, a maintainer | not named | The hook-lookups change (#548, #1125); #1665's plan: start the session watch during the first walk. Pull request: #1715. | #1125: 1.5 to 1.0 ms a request on Windows 11. |
| 19 | Daemon memory grows with the day: laptop 775 to 1,097 MB against 600 green | cost | not started | us | 3 | The idle-memory change (#1372), built at commit f51f11f7f7: close a runtime no session uses after 15 minutes, or past a bound the pull request names. Pull request: none of the six. | Its new test expects all 25 runtimes closed, or the count at the bound. |
| 20 | main green 64.80% of the time against 95% | cost | in flight; not started | us | 8 | The test-flakes change (#1453, #1454, #1477); the engine-checks change (#1679, #1146). Pull request: #1717. | #1453: 12 of 30 Windows runs failing to 0 of 30. #1454: 98 of 200 ext4 runs failing to 0 of 200. #1477: the cause of 6 of the 19 provider smoke failures since 1 December. |
| 21 | CI p90 33.37 min against 25; shards 34.34% and 84.55% over even | cost | no change named | us | 8 | None named: the assessment's next step is the timing table's missing files and even shards. Pull request: none of the six. | None given. |
| 22 | The laptop runs our build 30; 0.3.0 is on main, not released | cost | waiting on a maintainer | a maintainer | 6 | #1641 (its checks pass), the six pull requests of this report and the other planned changes, then the maintainers' 0.3.0 release. Pull request: #1716, #1718, #1715, #1717, #1714, #1713. | None given. |
| 23 | rerail scrub exits 1 on every run and leaves secrets behind | privacy | in flight | us | not named | The scrub change (#1271, then #1293, #1292 and #1421 on its branch). Pull request: #1714. | None given. |

| # | What a user loses | The gap, measured |
| ---: | --- | --- |
| 1 | Every Python-pack user on main, and on 0.3.0 once it ships, gets no check and no steer on a session's first edit. The check stops at the 60 s deadline with 232 budget failures and Stop answers empty after 15 s. Each new worker a busy session starts loses its first check the same way. | Main and 0.3.0: the first edit is never steered; the rules bandit-b307-eval, ruff-e722-bare-except and bandit-b110-try-except-pass all missed. 0.2.7 steers the same edit in about 6 s. Our level: the steer comes with the write's own result, within 1 s. |
| 2 | On a busy machine an agent breaks a rule and hears nothing in the reply to its write; some breaks are never steered. In the judged pair the real agent turn got no steer in its write turn under either agent. | Run c1-w-7a224284-1214 (Windows 11, main 7a22428435): 0 of 21 planted breaks steered in the edit's own answer, under Claude Code and under Codex; 6 of 21 (Claude Code) and 4 of 21 (Codex) never steered. Our level: every break steered, under each agent. |
| 3 | A team on Antigravity's CLI or IDE gets no check and no steer on any edit. | 0 of 8 criteria; all seven Antigravity checks red. Rerail has no Antigravity host at main 8727ee261e; its hosts are claude, codex, cursor, omp and pi. |
| 4 | Rules a person turned on never steer. 39 pack rules wait for their packs' next versions. On the laptop the seven Node rules run on Log (recorded, never steered) in 144 checkouts to keep turn ends short. With Node pack 0.1.9 on disk, main runs none of the pack's rules and `rerail scan --pack node` says the pack is not installed. | Our level: all 17 repositories started, each with its rules. Now 17 of 17 started with 39 plus 7 rules not steering; Node pack 0.1.9, over main's 1 MiB rule-file limit, runs 0 rules. |
| 5 | Under Codex on Windows, a cmd.exe copy that writes a rule break is logged in Log only and the agent never hears of it, while a redirect of the same bytes is steered. A native Codex child's edits count under its parent, and a steer for the child's edit can reach the parent's next hook. | Not met under Codex. Run 5 at the published 0.2.6 (10 December): 0 of 16 Codex checks met, 10 not met, 6 in part; the copy unsteered at both versions tried, the redirect steered after 5,168 ms. Our level: steered as under Claude Code, with the write's own result. #1459's fix (#1549, in 0.2.6) has no run through the real Codex program yet. |
| 6 | A shell write made while the daemon is down is never checked after the daemon comes back, under Claude Code's hooks and under Codex's. In Codex run 5 the first edit after a restart had no audit and no steer. | Our level: the next tool event is served and checked with nothing typed. Now that write is never checked. |
| 7 | When one page of rerail.sqlite is damaged, every hook event in that checkout fails and is lost, while `rerail status` exits 0 and says the daemon runs. daemon.log names nothing. | Our level: 0 failed hooks. Now every event of that checkout fails. How often a page is damaged: not read. |
| 8 | With Follow .gitignore on, a file a session stops ignoring stays unchecked until every session on that checkout ends, so an agent's shell edit to it is never steered. | Never steered until all sessions end; our level: steered with the write. |
| 9 | When Git gives no answer, the outer checkout's rules steer the agent on a submodule's files (#1158), or the agent is told to fix the person's own uncommitted code (#1135). A write that lands mid-walk can be checked as the agent's (#1474). A power cut right after a hook rewrites held steers loses them (#1407). | Our level: no steer for text the agent did not write, and no held steer lost. Each case needs Git to fail, a race or a crash; how often: not read. |
| 10 | On the laptop the median tool call waits half a second or more for Rerail's hooks, and one in twenty waits 2 to 4 s. | Hours ending 02:55 to 05:55 on 15 December: medians 530, 1,734, 563 and 780 ms against 300 ms amber and 150 ms green; p95 2,270 to 3,762 ms against 1,000 ms amber and 500 ms green. At 08:00 the daemon's main thread spent 54.5% of its sample in the catalog's worktree refresh (self time realpath 20.1%, existsSync 10.9%, readFileUtf8 10.8%) and 33.3% under event ingest in checkout path lookups; at 08:59 it was 82.6% idle. The 23:55 hour of 14 December passed our 2 s alarm line with the main thread 99% idle: the wait was the hook processes' own start. |
| 11 | Under load, one tool call in twenty waits over 0.8 s under Claude Code and over 1.5 s under Codex; the slowest waited 16.5 s and 18.0 s. | Pair c1-w-7a224284-1214: p95 819 ms on a 117 ms floor (limit 617 ms, 202 ms over) under Claude Code; 1,557 ms on 392 ms (limit 892 ms, 665 ms over) under Codex. |
| 12 | While Git runs past its 10 s limit for one folder, every lookup of that folder holds the daemon's single thread for 10 s; sessions in other folders get hooks of 12 s or more and lose their session start. With no daemon running, each hook waits its own 10 s lookup (20 s at a session start), answers {} and records nothing. | Session start lost in 10 of 10 runs; HTTP requests wait 17 to 38 s. Our level: a Rerail hook under 3 s. |
| 13 | On Windows a turn that ends right after an edit waits 1.4 to 1.8 s at Stop with the Node pack's defaults, and a tool call made meanwhile waits as long. To avoid it the laptop runs the seven slow Node rules on Log (rank 4). | 1.4 to 1.8 s, against 150 ms with Node pack 0.1.9; our green level for a turn's end is 500 ms. Not measured on main's 0.3.0 engine. |
| 14 | When no daemon runs, a session's first hook waits for two extra Node processes and the daemon's whole start. A daemon stop that finds events still running after 10 s gives every waiting hook 'socket hang up'. | About 2 s idle and 7 to 9 s on a busy 8-processor Windows 11 machine, where later hooks take 0.3 to 0.5 s. Our level: a session waits 2 s or less at its start. |
| 15 | Every Claude Code tool call starts one or two Node processes and loads a 3.1 MB bundle, even in a checkout where Rerail is stopped. Codex and Cursor hooks pay the same. | Linux replay: 282 ms a call at the median against 11 ms with posted hooks; 13.2 s on one loaded Windows laptop; a stopped checkout 136 ms against 35 ms for `node -e 0`. |
| 16 | Under Codex every hook costs about half a second before Rerail does any work. | Run 5 at 0.2.6: 522 ms median and 559 ms p95 by Codex's clock, the daemon's share 16 and 22 ms. Run 2: 466.5 and 675 ms against Claude Code's 309 and 490 ms on the same machine; our level asks for within 10% of Claude Code. Under load the Codex floor was 392 ms against 117. |
| 17 | After every daemon restart the first walk of each checkout reads and hashes every source file again; on large checkouts hooks wait and checks show as pending for minutes. | Minutes on large checkouts, by the issue; not measured in the sources read. Our level: a Rerail hook under 3 s. |
| 18 | Each hook's start check and each session's first shell command do work that grows with the number of worktrees and files. | #548: 0.14 to 0.70 ms a call at 10 to 300 sibling worktrees. #1125: 1.5 ms a request against 1.0 ms with one lookup on Windows 11. #1665: the first shell command relists 52 folders, 28.4 ms on Linux and 80.4 ms on Windows for 2,000 files. |
| 19 | The daemon keeps every checkout a session worked in loaded for its whole life, so its memory grows with the day's work. | #1372's report: 25 runtimes and 1,342 MB private after 70 minutes. Laptop, night of 15 December: working set 775 to 1,097 MB, one sample of 2,856 MB on 14 December. Our memory level: green 600 MB, amber 1,500 MB. |
| 20 | Contributors and maintainers rerun CI and wait: main is red about a third of the time. | main green 64.80% of the time (level 95%). 885 cases passed on rerun, 875 with no open issue or pull request (level: 0 open). The last 2 reviews of our tests against the maintainers' testing rubric read PARTIAL. |
| 21 | A pull request's CI runs long at the tail because shards are uneven and the timing table that plans them is stale. | CI p90 33.37 min (level 25). The slowest unit-test shard 34.34% (Linux) and 84.55% (Windows) over even (level 5%). 13.66% of runs start cold (level 5%). The timing table 29.22% and 54.89% off, 33 files missing (level 10%, none missing). |
| 22 | A user of the published Rerail lacks the fixes the laptop runs. | The laptop runs our build 30. npm's 0.2.6 held 4 of build 28's 17 patches and lacked 11; 0.3.0 is on main, not released. |
| 23 | `rerail scrub` leaves secrets behind. One event copy it cannot decode stops the whole scrub on every run; file-manager copies, joined ledger lines and hook-failure reasons keep their secrets. Our triage rates #1271 at user value 1; it sits last here only because this list ranks steers, hook waits and cost first. | Our level: what Rerail writes holds no secret. Now each run exits 1 asking for a retry that cannot finish (#1271). |

## 18. How to review a change with this report

*If you review one of these pull requests, which figures must it hold up, and how do you check them?*

### What each pull request is accountable for

| Pull request | Figures in this report | Gaps it works on (section 17) | What would show it worked |
| --- | --- | --- | --- |
| #1641 | F61 to F64 | 10, 11, 22 | The Claude Code hook's first line to request sent stays near 89.19 ms at the median on Linux (F62); on the laptop, the slow hours with an idle daemon lose the hook start's own wait. |
| #1716 | F57 to F60, F67 to F71 | 10, 11, 14 | A fresh Windows session's median hook at or under 115.0 ms (F58); a cold SessionStart near 845.5 ms on Windows (F70); a session's first hook within 2 s on a busy machine. |
| #1718 | F1 to F28, F93, F94 | 2, 11 | 21 of 21 planted breaks steered in the edit's own answer under each agent in the next judged load run; the turn's end at 8 sessions near 477 ms at the median (F1); the one-session turn end no worse than main's 2,254 ms (F5). |
| #1715 | F29 to F47, F72, F73, F77 to F79, F92 | 10, 11, 18 | The catalog's share of the daemon's busy time near 2 to 6% (F33, F36); hook p95 at 8 sessions near 109 ms (F47); laptop hours with no restart for a busy catalog refresh. |
| #1717 | F48 to F56 (F51 to F56 from a commit that goes into no pull request) | 1, 4, 13, 20 | A Python session's first edit steered (0.2.7 does it in about 6 s); the Windows Stop after a one-line edit at 880.5 ms or lower (F48); no finding lost with a second writer. |
| #1714 | none yet | 7, 9, 23 | No failed hook from a damaged page; `rerail scrub` exits 0 and leaves no secret; the sync's cost near 4.4 to 5.5 ms on the hook median. |
| #1713 | F89 (a cost) | 9 | The walk over 300 nested repositories near 5.72 ms per pass; no steer for text the agent did not write. |

### How to re-run a measurement

The sources behind this report hold the results and how each was read, not ready-to-run command lines. Here is what they give:

- Before-and-after figures. Each runs Rerail's main branch and the change on one machine with the same input. Where a change has a pull request description, its section 'How you tested it' names the machine, the two revisions, the number of runs and their order. For example, #1641's description alternates main and the change 40 times after one warm-up pair, on Linux x64 with an Intel Core i5-14400, each sample in a fresh Node 24.21.0 process with the compile cache off.
- The load test. Each run leaves a folder named after the run, such as c1-w-7a224284-1214, holding comparison.md (the verdict table), summary.json and cell.json for each agent (figures and checks), meta.json, run.log and machine.txt. A repeat uses the revision, rule packs and script that folder records, on a Windows 11 machine with 8 processors and nothing else running.
- The laptop's hours. Our script hours_table.py reads Rerail's hook times from Claude Code's transcripts and prints one row per clock hour; levels follow the table in section 2.
- Our merged pull requests: `gh pr list -R neralabs/rerail --author @me`, read on 15 December and kept to merges since 1 December.

### What is still unmeasured or unproved

- Most figures were read on Linux: on one 16-core server shared with other work, or on a change author's own script. Windows runs under load are owed for the turn-end, catalog and engine groups.
- No change has run on the Windows load test that failed on 14 December. The Linux half of that test gave no figure in three tries.
- At its own pairing, the lost-checks change read 0 of 21 unsteered on both main and the change (F6), so that run shows no steer gain for it.
- The lost-checks change makes the one-session turn end worse, 2,254 to 2,822 ms (F5), and leaves the file-local queue wait p95 at 8,237 ms against a 500 ms target (F4).
- The engine figures F51 to F56 come from a commit whose file list drops findings when a second writer edits; that part goes into no pull request.
- The pack-prep change (#1681), the engine-checks change, all three storage changes, the git-no-answer change and the Windows observer change have no before-and-after figure. The #1603 fix has only a cost figure (F89).
- Our last two reviews of the tests our pull requests add, against the maintainers' testing rubric, read PARTIAL.
- Four figures name no machine (F12, F85, F92, F93). Four come from our targets file and the 14 December assessment rather than a run-log entry of their own (F2, F3, F5, F6). For F103 and F104 the source does not say which build each number belongs to; we read the first as build 28's.
- Restarts on the laptop are a floor. On 2 December our log counts 17 stalls, but only 14 entries name a restart; on 3 December the 19th and 22nd stalls have no entry. The 4 December 10:22 restart comes from our targets file alone.
- On 9 December the daemon's fifth self-ending is not in the entries read, and two ends on 9 and 10 December are known only to the hour. Drops in memory that our targets file mentions without naming a new daemon are not counted.
- The 7 December reboot sits between 11:50 and 11:58. The hour rows run on whole clock hours, while our log quotes hours ending at :55, so figures at the edges differ a little.
- 13 December's worst hour, 19,276 ms, is a single hook during the power-outage pause; the worst hour with more than one hook read 969 ms. 15 December covers 00:00 to 10:00 only.
- The hour script did not read the laptop's memory, processor or status figures; they appear only in event text. Codex has no hour rows on the laptop, and Antigravity has no reader.
- The judged run's build did not record lost hook events. The 6 December pack comparison has no revision and no figures. The Linux runs gave no figures: Git LFS pointers on 7 December, a missing job client configuration on 8 and 15 December.
- The benchmark store stops at 9 December. The 7 and 14 December load figures come from different versions of the load script and do not compare one to one.
- How often Git gives no answer, a database page is damaged, or a restart rehashes every file (#611) is not read. The tracker closed #1563 as not planned on 10 December, yet the 15 December assessment still lists it as a blocker for the goals 'steering proven' and 'comes back by itself'.
- This report's own readings: better or worse for each figure and its ratio; each gap's state, who it waits on, its criterion, its short line and the gap figures; whether each benchmark set ran; and the working-hour medians and per-day rates, computed from the laptop's hour rows.

## 19. Sources and conventions

Three files built on 15 December 2026 hold every figure: runs.json (before-and-after figures, load runs, the benchmark plan and our merged pull requests), laptop.json (the laptop's hours, days, phases and events, read to 10:29 Eastern) and opportunities.json (the criteria, start against now, and the 23 gaps, from the assessment of 15 December at 06:14 and our triage of 09:01). They draw on our run log, our targets file, the load test's result folders, our benchmark store, the pull request descriptions of our changes, and GitHub's list of our pull requests.

Times are the laptop's (Eastern, UTC-5) unless marked; merge days are UTC days, as GitHub records them. 'Not read' means the source holds no figure; it never means zero. Each figure keeps the unit and decimals its source gives. The HTML version of this report carries every figure it draws in a data block inside the page.

The six pull request numbers are placeholders until the pull requests open: #1716, #1718, #1715, #1717, #1714 and #1713.

## Every laptop hour

One row per clock hour, 1 December 00:00 to 15 December 09:00, laptop time. 'No hook' means the hour held no Rerail hook; its median and p95 are not read.

| Hour starting | Hooks | Median | p95 | 8 s or more | Failed | Level |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| 2026-12-01 00:00 | 1,456 | 9,973 ms | 29,310 ms | 860 | 0 | red |
| 2026-12-01 01:00 | 1,325 | 12,342 ms | 53,509 ms | 880 | 2 | red |
| 2026-12-01 02:00 | 1,550 | 10,006 ms | 36,196 ms | 942 | 0 | red |
| 2026-12-01 03:00 | 463 | 10,084 ms | 30,538 ms | 285 | 6 | red |
| 2026-12-01 04:00 | 0 | no hook | no hook | 0 | 0 | no hook |
| 2026-12-01 05:00 | 292 | 236 ms | 919 ms | 3 | 0 | amber |
| 2026-12-01 06:00 | 2,536 | 362 ms | 1,408 ms | 21 | 0 | red |
| 2026-12-01 07:00 | 2,230 | 446 ms | 1,298 ms | 4 | 0 | red |
| 2026-12-01 08:00 | 2,685 | 551 ms | 1,885 ms | 1 | 0 | red |
| 2026-12-01 09:00 | 3,604 | 1,713 ms | 6,286 ms | 92 | 0 | red |
| 2026-12-01 10:00 | 1,767 | 272 ms | 1,779 ms | 13 | 0 | red |
| 2026-12-01 11:00 | 880 | 381 ms | 1,067 ms | 2 | 0 | red |
| 2026-12-01 12:00 | 1,665 | 732 ms | 2,647 ms | 4 | 0 | red |
| 2026-12-01 13:00 | 4,713 | 854 ms | 10,809 ms | 410 | 0 | red |
| 2026-12-01 14:00 | 4,106 | 325 ms | 1,132 ms | 11 | 0 | red |
| 2026-12-01 15:00 | 2,945 | 722 ms | 7,201 ms | 127 | 0 | red |
| 2026-12-01 16:00 | 3,484 | 266 ms | 766 ms | 0 | 0 | amber |
| 2026-12-01 17:00 | 4,418 | 461 ms | 2,383 ms | 23 | 0 | red |
| 2026-12-01 18:00 | 3,563 | 561 ms | 1,804 ms | 16 | 0 | red |
| 2026-12-01 19:00 | 4,719 | 1,314 ms | 5,398 ms | 54 | 0 | red |
| 2026-12-01 20:00 | 4,525 | 1,433 ms | 5,988 ms | 101 | 0 | red |
| 2026-12-01 21:00 | 5,255 | 3,748 ms | 14,124 ms | 1,071 | 0 | red |
| 2026-12-01 22:00 | 7,404 | 1,066 ms | 9,376 ms | 477 | 0 | red |
| 2026-12-01 23:00 | 4,499 | 802 ms | 3,947 ms | 63 | 0 | red |
| 2026-12-02 00:00 | 3,120 | 2,586 ms | 19,744 ms | 584 | 0 | red |
| 2026-12-02 01:00 | 2,713 | 1,178 ms | 15,143 ms | 303 | 1 | red |
| 2026-12-02 02:00 | 2,555 | 753 ms | 10,423 ms | 250 | 0 | red |
| 2026-12-02 03:00 | 4,068 | 615 ms | 3,149 ms | 43 | 0 | red |
| 2026-12-02 04:00 | 4,086 | 1,243 ms | 9,623 ms | 298 | 0 | red |
| 2026-12-02 05:00 | 4,454 | 616 ms | 1,834 ms | 7 | 0 | red |
| 2026-12-02 06:00 | 5,602 | 2,300 ms | 18,829 ms | 981 | 0 | red |
| 2026-12-02 07:00 | 5,466 | 861 ms | 3,844 ms | 43 | 0 | red |
| 2026-12-02 08:00 | 4,929 | 1,392 ms | 5,333 ms | 74 | 0 | red |
| 2026-12-02 09:00 | 3,288 | 1,553 ms | 14,402 ms | 262 | 2 | red |
| 2026-12-02 10:00 | 3,285 | 872 ms | 3,561 ms | 43 | 1 | red |
| 2026-12-02 11:00 | 3,849 | 1,259 ms | 4,516 ms | 94 | 0 | red |
| 2026-12-02 12:00 | 3,775 | 1,549 ms | 12,830 ms | 214 | 3 | red |
| 2026-12-02 13:00 | 2,702 | 1,392 ms | 5,829 ms | 115 | 1 | red |
| 2026-12-02 14:00 | 3,631 | 1,189 ms | 15,733 ms | 483 | 0 | red |
| 2026-12-02 15:00 | 3,806 | 1,099 ms | 12,393 ms | 217 | 0 | red |
| 2026-12-02 16:00 | 3,487 | 1,049 ms | 4,078 ms | 75 | 0 | red |
| 2026-12-02 17:00 | 2,692 | 1,725 ms | 9,243 ms | 157 | 2 | red |
| 2026-12-02 18:00 | 2,483 | 2,526 ms | 16,245 ms | 228 | 1 | red |
| 2026-12-02 19:00 | 3,843 | 1,653 ms | 13,006 ms | 238 | 0 | red |
| 2026-12-02 20:00 | 3,299 | 1,645 ms | 11,729 ms | 213 | 0 | red |
| 2026-12-02 21:00 | 4,614 | 682 ms | 12,251 ms | 273 | 2 | red |
| 2026-12-02 22:00 | 4,394 | 555 ms | 3,589 ms | 168 | 0 | red |
| 2026-12-02 23:00 | 5,026 | 458 ms | 1,781 ms | 118 | 1 | red |
| 2026-12-03 00:00 | 2,532 | 2,001 ms | 14,447 ms | 239 | 0 | red |
| 2026-12-03 01:00 | 2,288 | 3,150 ms | 20,778 ms | 330 | 0 | red |
| 2026-12-03 02:00 | 2,379 | 2,421 ms | 15,458 ms | 224 | 1 | red |
| 2026-12-03 03:00 | 2,293 | 2,993 ms | 12,285 ms | 198 | 1 | red |
| 2026-12-03 04:00 | 2,332 | 2,658 ms | 8,038 ms | 118 | 0 | red |
| 2026-12-03 05:00 | 3,403 | 1,975 ms | 11,109 ms | 222 | 1 | red |
| 2026-12-03 06:00 | 2,875 | 1,409 ms | 8,806 ms | 149 | 0 | red |
| 2026-12-03 07:00 | 2,750 | 3,243 ms | 17,548 ms | 644 | 0 | red |
| 2026-12-03 08:00 | 1,302 | 2,232 ms | 11,466 ms | 127 | 0 | red |
| 2026-12-03 09:00 | 3,403 | 3,159 ms | 9,310 ms | 290 | 0 | red |
| 2026-12-03 10:00 | 2,871 | 2,215 ms | 7,351 ms | 117 | 0 | red |
| 2026-12-03 11:00 | 2,643 | 6,309 ms | 25,899 ms | 1,108 | 0 | red |
| 2026-12-03 12:00 | 3,651 | 4,603 ms | 22,021 ms | 1,138 | 0 | red |
| 2026-12-03 13:00 | 2,130 | 9,283 ms | 29,477 ms | 1,232 | 0 | red |
| 2026-12-03 14:00 | 2,288 | 5,616 ms | 22,700 ms | 706 | 0 | red |
| 2026-12-03 15:00 | 3,670 | 5,363 ms | 21,317 ms | 1,279 | 0 | red |
| 2026-12-03 16:00 | 3,067 | 6,706 ms | 19,698 ms | 1,300 | 0 | red |
| 2026-12-03 17:00 | 3,244 | 1,128 ms | 7,796 ms | 150 | 0 | red |
| 2026-12-03 18:00 | 7,019 | 1,341 ms | 9,576 ms | 458 | 0 | red |
| 2026-12-03 19:00 | 6,520 | 589 ms | 2,598 ms | 34 | 0 | red |
| 2026-12-03 20:00 | 4,785 | 1,913 ms | 18,815 ms | 816 | 0 | red |
| 2026-12-03 21:00 | 5,470 | 858 ms | 3,263 ms | 27 | 0 | red |
| 2026-12-03 22:00 | 3,992 | 1,277 ms | 4,891 ms | 49 | 0 | red |
| 2026-12-03 23:00 | 3,933 | 1,390 ms | 4,191 ms | 15 | 0 | red |
| 2026-12-04 00:00 | 3,817 | 2,580 ms | 8,855 ms | 274 | 0 | red |
| 2026-12-04 01:00 | 3,340 | 2,798 ms | 8,946 ms | 232 | 0 | red |
| 2026-12-04 02:00 | 3,259 | 2,675 ms | 8,279 ms | 175 | 0 | red |
| 2026-12-04 03:00 | 3,514 | 3,106 ms | 9,667 ms | 317 | 0 | red |
| 2026-12-04 04:00 | 3,972 | 899 ms | 8,173 ms | 210 | 0 | red |
| 2026-12-04 05:00 | 4,082 | 318 ms | 1,286 ms | 0 | 0 | red |
| 2026-12-04 06:00 | 3,974 | 940 ms | 3,420 ms | 24 | 0 | red |
| 2026-12-04 07:00 | 3,519 | 1,951 ms | 6,019 ms | 54 | 0 | red |
| 2026-12-04 08:00 | 2,779 | 3,638 ms | 36,048 ms | 597 | 1 | red |
| 2026-12-04 09:00 | 1,047 | 34,164 ms | 49,708 ms | 955 | 9 | red |
| 2026-12-04 10:00 | 1,917 | 4,111 ms | 39,570 ms | 540 | 3 | red |
| 2026-12-04 11:00 | 2,624 | 1,918 ms | 6,261 ms | 49 | 0 | red |
| 2026-12-04 12:00 | 2,433 | 1,229 ms | 5,182 ms | 47 | 0 | red |
| 2026-12-04 13:00 | 1,721 | 14,091 ms | 40,960 ms | 1,132 | 1 | red |
| 2026-12-04 14:00 | 2,332 | 4,308 ms | 11,020 ms | 394 | 0 | red |
| 2026-12-04 15:00 | 2,122 | 4,518 ms | 12,412 ms | 428 | 0 | red |
| 2026-12-04 16:00 | 1,624 | 2,084 ms | 7,183 ms | 59 | 1 | red |
| 2026-12-04 17:00 | 2,186 | 727 ms | 4,525 ms | 40 | 0 | red |
| 2026-12-04 18:00 | 2,171 | 791 ms | 2,830 ms | 23 | 0 | red |
| 2026-12-04 19:00 | 1,022 | 718 ms | 1,837 ms | 3 | 0 | red |
| 2026-12-04 20:00 | 606 | 805 ms | 1,789 ms | 3 | 0 | red |
| 2026-12-04 21:00 | 850 | 698 ms | 1,599 ms | 0 | 0 | red |
| 2026-12-04 22:00 | 918 | 863 ms | 9,763 ms | 61 | 0 | red |
| 2026-12-04 23:00 | 1,164 | 1,260 ms | 6,550 ms | 39 | 0 | red |
| 2026-12-05 00:00 | 1,344 | 1,088 ms | 4,746 ms | 8 | 0 | red |
| 2026-12-05 01:00 | 1,339 | 1,429 ms | 6,010 ms | 31 | 0 | red |
| 2026-12-05 02:00 | 944 | 985 ms | 4,154 ms | 6 | 0 | red |
| 2026-12-05 03:00 | 714 | 992 ms | 4,033 ms | 3 | 0 | red |
| 2026-12-05 04:00 | 676 | 1,341 ms | 5,459 ms | 7 | 0 | red |
| 2026-12-05 05:00 | 737 | 1,648 ms | 5,822 ms | 14 | 0 | red |
| 2026-12-05 06:00 | 899 | 3,490 ms | 14,810 ms | 170 | 1 | red |
| 2026-12-05 07:00 | 1,417 | 5,366 ms | 18,912 ms | 454 | 1 | red |
| 2026-12-05 08:00 | 1,070 | 1,581 ms | 6,315 ms | 21 | 0 | red |
| 2026-12-05 09:00 | 440 | 875 ms | 4,666 ms | 5 | 0 | red |
| 2026-12-05 10:00 | 569 | 2,611 ms | 13,271 ms | 83 | 0 | red |
| 2026-12-05 11:00 | 1,051 | 2,447 ms | 9,538 ms | 91 | 0 | red |
| 2026-12-05 12:00 | 1,092 | 1,096 ms | 4,623 ms | 13 | 0 | red |
| 2026-12-05 13:00 | 668 | 1,323 ms | 6,694 ms | 20 | 0 | red |
| 2026-12-05 14:00 | 484 | 3,297 ms | 12,773 ms | 81 | 0 | red |
| 2026-12-05 15:00 | 788 | 1,216 ms | 5,989 ms | 17 | 0 | red |
| 2026-12-05 16:00 | 402 | 942 ms | 5,735 ms | 10 | 0 | red |
| 2026-12-05 17:00 | 421 | 1,750 ms | 7,912 ms | 20 | 0 | red |
| 2026-12-05 18:00 | 653 | 2,009 ms | 9,777 ms | 45 | 0 | red |
| 2026-12-05 19:00 | 720 | 2,349 ms | 12,940 ms | 120 | 1 | red |
| 2026-12-05 20:00 | 812 | 1,575 ms | 6,794 ms | 22 | 0 | red |
| 2026-12-05 21:00 | 977 | 1,714 ms | 8,613 ms | 59 | 0 | red |
| 2026-12-05 22:00 | 752 | 1,268 ms | 5,559 ms | 8 | 0 | red |
| 2026-12-05 23:00 | 958 | 2,450 ms | 13,373 ms | 125 | 0 | red |
| 2026-12-06 00:00 | 838 | 1,505 ms | 6,368 ms | 17 | 0 | red |
| 2026-12-06 01:00 | 258 | 1,097 ms | 6,003 ms | 3 | 0 | red |
| 2026-12-06 02:00 | 216 | 1,703 ms | 7,575 ms | 8 | 0 | red |
| 2026-12-06 03:00 | 445 | 1,130 ms | 5,465 ms | 5 | 0 | red |
| 2026-12-06 04:00 | 226 | 1,213 ms | 5,338 ms | 5 | 0 | red |
| 2026-12-06 05:00 | 214 | 1,227 ms | 6,870 ms | 7 | 0 | red |
| 2026-12-06 06:00 | 1,219 | 2,718 ms | 16,747 ms | 234 | 0 | red |
| 2026-12-06 07:00 | 903 | 2,170 ms | 8,020 ms | 46 | 0 | red |
| 2026-12-06 08:00 | 1,005 | 3,266 ms | 9,980 ms | 119 | 0 | red |
| 2026-12-06 09:00 | 1,717 | 7,909 ms | 31,695 ms | 839 | 0 | red |
| 2026-12-06 10:00 | 1,722 | 8,497 ms | 37,665 ms | 922 | 2 | red |
| 2026-12-06 11:00 | 1,526 | 5,718 ms | 13,591 ms | 439 | 0 | red |
| 2026-12-06 12:00 | 950 | 4,019 ms | 15,774 ms | 193 | 0 | red |
| 2026-12-06 13:00 | 1,490 | 6,423 ms | 24,163 ms | 589 | 0 | red |
| 2026-12-06 14:00 | 1,704 | 7,196 ms | 18,513 ms | 757 | 0 | red |
| 2026-12-06 15:00 | 1,744 | 8,677 ms | 19,372 ms | 944 | 0 | red |
| 2026-12-06 16:00 | 1,788 | 9,331 ms | 22,482 ms | 1,050 | 0 | red |
| 2026-12-06 17:00 | 1,382 | 11,695 ms | 41,992 ms | 955 | 1 | red |
| 2026-12-06 18:00 | 1,749 | 6,056 ms | 15,127 ms | 610 | 0 | red |
| 2026-12-06 19:00 | 1,143 | 4,696 ms | 23,745 ms | 378 | 1 | red |
| 2026-12-06 20:00 | 1,525 | 14,487 ms | 42,834 ms | 1,118 | 5 | red |
| 2026-12-06 21:00 | 3,000 | 1,158 ms | 4,472 ms | 48 | 1 | red |
| 2026-12-06 22:00 | 2,179 | 659 ms | 2,578 ms | 7 | 0 | red |
| 2026-12-06 23:00 | 971 | 1,468 ms | 4,632 ms | 5 | 0 | red |
| 2026-12-07 00:00 | 665 | 1,302 ms | 5,089 ms | 4 | 0 | red |
| 2026-12-07 01:00 | 968 | 1,544 ms | 4,106 ms | 2 | 0 | red |
| 2026-12-07 02:00 | 842 | 1,095 ms | 3,232 ms | 1 | 0 | red |
| 2026-12-07 03:00 | 100 | 741 ms | 2,455 ms | 1 | 0 | red |
| 2026-12-07 04:00 | 204 | 706 ms | 1,858 ms | 1 | 0 | red |
| 2026-12-07 05:00 | 626 | 1,970 ms | 27,727 ms | 94 | 1 | red |
| 2026-12-07 06:00 | 1,734 | 2,654 ms | 9,527 ms | 153 | 0 | red |
| 2026-12-07 07:00 | 2,553 | 6,362 ms | 28,031 ms | 1,081 | 0 | red |
| 2026-12-07 08:00 | 2,009 | 6,723 ms | 25,361 ms | 859 | 0 | red |
| 2026-12-07 09:00 | 2,115 | 8,330 ms | 27,036 ms | 1,098 | 0 | red |
| 2026-12-07 10:00 | 1,936 | 10,614 ms | 32,669 ms | 1,180 | 0 | red |
| 2026-12-07 11:00 | 1,825 | 11,336 ms | 37,169 ms | 1,118 | 2 | red |
| 2026-12-07 12:00 | 13,117 | 1,076 ms | 6,166 ms | 340 | 0 | red |
| 2026-12-07 13:00 | 11,926 | 803 ms | 3,821 ms | 109 | 0 | red |
| 2026-12-07 14:00 | 9,114 | 569 ms | 2,139 ms | 107 | 0 | red |
| 2026-12-07 15:00 | 8,474 | 707 ms | 2,879 ms | 58 | 0 | red |
| 2026-12-07 16:00 | 6,006 | 1,090 ms | 7,681 ms | 287 | 0 | red |
| 2026-12-07 17:00 | 1,921 | 323 ms | 1,632 ms | 20 | 0 | red |
| 2026-12-07 18:00 | 1,470 | 242 ms | 1,079 ms | 4 | 1 | red |
| 2026-12-07 19:00 | 788 | 239 ms | 916 ms | 2 | 0 | amber |
| 2026-12-07 20:00 | 590 | 325 ms | 1,083 ms | 1 | 0 | red |
| 2026-12-07 21:00 | 457 | 342 ms | 1,249 ms | 5 | 0 | red |
| 2026-12-07 22:00 | 604 | 397 ms | 1,453 ms | 2 | 0 | red |
| 2026-12-07 23:00 | 606 | 633 ms | 1,656 ms | 2 | 0 | red |
| 2026-12-08 00:00 | 816 | 913 ms | 2,209 ms | 1 | 0 | red |
| 2026-12-08 01:00 | 484 | 837 ms | 1,921 ms | 1 | 0 | red |
| 2026-12-08 02:00 | 763 | 326 ms | 1,014 ms | 1 | 0 | red |
| 2026-12-08 03:00 | 899 | 296 ms | 1,097 ms | 2 | 0 | red |
| 2026-12-08 04:00 | 297 | 485 ms | 1,257 ms | 1 | 0 | red |
| 2026-12-08 05:00 | 506 | 604 ms | 1,912 ms | 2 | 0 | red |
| 2026-12-08 06:00 | 785 | 330 ms | 1,226 ms | 5 | 0 | red |
| 2026-12-08 07:00 | 209 | 790 ms | 1,677 ms | 0 | 0 | red |
| 2026-12-08 08:00 | 514 | 514 ms | 1,508 ms | 0 | 0 | red |
| 2026-12-08 09:00 | 218 | 823 ms | 2,327 ms | 0 | 0 | red |
| 2026-12-08 10:00 | 0 | no hook | no hook | 0 | 0 | no hook |
| 2026-12-08 11:00 | 165 | 329 ms | 1,297 ms | 6 | 0 | red |
| 2026-12-08 12:00 | 358 | 200 ms | 609 ms | 0 | 0 | amber |
| 2026-12-08 13:00 | 337 | 196 ms | 622 ms | 0 | 0 | amber |
| 2026-12-08 14:00 | 231 | 218 ms | 659 ms | 0 | 0 | amber |
| 2026-12-08 15:00 | 395 | 213 ms | 624 ms | 0 | 0 | amber |
| 2026-12-08 16:00 | 658 | 234 ms | 826 ms | 1 | 0 | amber |
| 2026-12-08 17:00 | 787 | 227 ms | 820 ms | 0 | 0 | amber |
| 2026-12-08 18:00 | 2,013 | 253 ms | 1,058 ms | 1 | 0 | red |
| 2026-12-08 19:00 | 1,344 | 277 ms | 990 ms | 0 | 0 | amber |
| 2026-12-08 20:00 | 2,918 | 339 ms | 3,167 ms | 14 | 0 | red |
| 2026-12-08 21:00 | 2,678 | 263 ms | 1,187 ms | 0 | 0 | red |
| 2026-12-08 22:00 | 1,253 | 230 ms | 764 ms | 1 | 0 | amber |
| 2026-12-08 23:00 | 2,122 | 362 ms | 1,267 ms | 0 | 0 | red |
| 2026-12-09 00:00 | 1,164 | 227 ms | 765 ms | 0 | 0 | amber |
| 2026-12-09 01:00 | 265 | 289 ms | 940 ms | 0 | 0 | amber |
| 2026-12-09 02:00 | 62 | 683 ms | 1,162 ms | 0 | 0 | red |
| 2026-12-09 03:00 | 196 | 274 ms | 871 ms | 0 | 0 | amber |
| 2026-12-09 04:00 | 195 | 257 ms | 942 ms | 0 | 0 | amber |
| 2026-12-09 05:00 | 162 | 286 ms | 862 ms | 0 | 0 | amber |
| 2026-12-09 06:00 | 223 | 244 ms | 868 ms | 0 | 0 | amber |
| 2026-12-09 07:00 | 1,093 | 374 ms | 980 ms | 1 | 0 | red |
| 2026-12-09 08:00 | 3,927 | 295 ms | 1,229 ms | 14 | 0 | red |
| 2026-12-09 09:00 | 2,782 | 264 ms | 950 ms | 3 | 0 | amber |
| 2026-12-09 10:00 | 2,315 | 278 ms | 893 ms | 2 | 0 | amber |
| 2026-12-09 11:00 | 2,412 | 443 ms | 1,476 ms | 24 | 0 | red |
| 2026-12-09 12:00 | 2,019 | 368 ms | 1,225 ms | 4 | 0 | red |
| 2026-12-09 13:00 | 3,269 | 383 ms | 1,218 ms | 8 | 0 | red |
| 2026-12-09 14:00 | 5,192 | 677 ms | 2,719 ms | 28 | 2 | red |
| 2026-12-09 15:00 | 6,643 | 837 ms | 4,260 ms | 91 | 0 | red |
| 2026-12-09 16:00 | 5,559 | 610 ms | 1,959 ms | 19 | 0 | red |
| 2026-12-09 17:00 | 3,714 | 937 ms | 6,488 ms | 96 | 0 | red |
| 2026-12-09 18:00 | 3,165 | 2,225 ms | 8,114 ms | 168 | 1 | red |
| 2026-12-09 19:00 | 3,568 | 742 ms | 9,591 ms | 221 | 1 | red |
| 2026-12-09 20:00 | 4,061 | 745 ms | 3,171 ms | 74 | 0 | red |
| 2026-12-09 21:00 | 4,733 | 621 ms | 2,820 ms | 32 | 0 | red |
| 2026-12-09 22:00 | 3,129 | 429 ms | 1,540 ms | 1 | 0 | red |
| 2026-12-09 23:00 | 2,665 | 464 ms | 1,817 ms | 27 | 1 | red |
| 2026-12-10 00:00 | 2,328 | 517 ms | 2,653 ms | 11 | 0 | red |
| 2026-12-10 01:00 | 2,695 | 777 ms | 2,693 ms | 11 | 0 | red |
| 2026-12-10 02:00 | 1,874 | 690 ms | 2,111 ms | 7 | 0 | red |
| 2026-12-10 03:00 | 1,683 | 774 ms | 2,275 ms | 1 | 0 | red |
| 2026-12-10 04:00 | 1,188 | 677 ms | 1,869 ms | 0 | 0 | red |
| 2026-12-10 05:00 | 777 | 615 ms | 1,734 ms | 1 | 0 | red |
| 2026-12-10 06:00 | 2,436 | 750 ms | 3,287 ms | 11 | 0 | red |
| 2026-12-10 07:00 | 841 | 338 ms | 5,088 ms | 40 | 3 | red |
| 2026-12-10 08:00 | 1,336 | 353 ms | 1,118 ms | 3 | 0 | red |
| 2026-12-10 09:00 | 2,402 | 565 ms | 2,434 ms | 6 | 0 | red |
| 2026-12-10 10:00 | 2,705 | 932 ms | 6,195 ms | 70 | 0 | red |
| 2026-12-10 11:00 | 1,253 | 1,003 ms | 4,629 ms | 33 | 0 | red |
| 2026-12-10 12:00 | 1,543 | 1,071 ms | 4,684 ms | 10 | 0 | red |
| 2026-12-10 13:00 | 1,333 | 1,257 ms | 5,519 ms | 24 | 0 | red |
| 2026-12-10 14:00 | 2,686 | 2,139 ms | 10,421 ms | 251 | 0 | red |
| 2026-12-10 15:00 | 2,584 | 1,545 ms | 10,117 ms | 198 | 1 | red |
| 2026-12-10 16:00 | 2,582 | 1,952 ms | 10,346 ms | 272 | 0 | red |
| 2026-12-10 17:00 | 3,518 | 1,185 ms | 6,927 ms | 140 | 0 | red |
| 2026-12-10 18:00 | 2,882 | 1,124 ms | 6,734 ms | 106 | 2 | red |
| 2026-12-10 19:00 | 2,972 | 528 ms | 1,849 ms | 10 | 0 | red |
| 2026-12-10 20:00 | 2,444 | 516 ms | 1,965 ms | 4 | 0 | red |
| 2026-12-10 21:00 | 2,479 | 544 ms | 2,205 ms | 1 | 0 | red |
| 2026-12-10 22:00 | 1,538 | 583 ms | 2,588 ms | 3 | 0 | red |
| 2026-12-10 23:00 | 1,361 | 779 ms | 3,199 ms | 8 | 0 | red |
| 2026-12-11 00:00 | 537 | 904 ms | 3,163 ms | 4 | 0 | red |
| 2026-12-11 01:00 | 742 | 774 ms | 2,666 ms | 1 | 0 | red |
| 2026-12-11 02:00 | 370 | 770 ms | 2,680 ms | 2 | 0 | red |
| 2026-12-11 03:00 | 789 | 527 ms | 2,199 ms | 2 | 0 | red |
| 2026-12-11 04:00 | 472 | 478 ms | 2,021 ms | 1 | 0 | red |
| 2026-12-11 05:00 | 719 | 631 ms | 2,612 ms | 3 | 0 | red |
| 2026-12-11 06:00 | 856 | 673 ms | 2,930 ms | 3 | 0 | red |
| 2026-12-11 07:00 | 793 | 930 ms | 3,217 ms | 3 | 0 | red |
| 2026-12-11 08:00 | 809 | 1,108 ms | 5,032 ms | 10 | 0 | red |
| 2026-12-11 09:00 | 729 | 1,236 ms | 4,918 ms | 12 | 0 | red |
| 2026-12-11 10:00 | 1,623 | 1,049 ms | 6,912 ms | 63 | 0 | red |
| 2026-12-11 11:00 | 1,664 | 873 ms | 5,268 ms | 26 | 0 | red |
| 2026-12-11 12:00 | 962 | 394 ms | 1,581 ms | 3 | 0 | red |
| 2026-12-11 13:00 | 2,165 | 472 ms | 2,195 ms | 4 | 0 | red |
| 2026-12-11 14:00 | 1,343 | 1,233 ms | 10,619 ms | 115 | 1 | red |
| 2026-12-11 15:00 | 1,590 | 2,000 ms | 12,085 ms | 184 | 0 | red |
| 2026-12-11 16:00 | 2,541 | 1,362 ms | 14,127 ms | 266 | 2 | red |
| 2026-12-11 17:00 | 1,062 | 648 ms | 3,093 ms | 7 | 0 | red |
| 2026-12-11 18:00 | 1,070 | 319 ms | 1,325 ms | 3 | 0 | red |
| 2026-12-11 19:00 | 980 | 521 ms | 1,847 ms | 0 | 0 | red |
| 2026-12-11 20:00 | 674 | 444 ms | 1,598 ms | 0 | 0 | red |
| 2026-12-11 21:00 | 808 | 499 ms | 2,296 ms | 6 | 0 | red |
| 2026-12-11 22:00 | 1,110 | 491 ms | 2,436 ms | 5 | 0 | red |
| 2026-12-11 23:00 | 927 | 495 ms | 1,867 ms | 5 | 0 | red |
| 2026-12-12 00:00 | 677 | 457 ms | 1,644 ms | 2 | 0 | red |
| 2026-12-12 01:00 | 276 | 457 ms | 1,659 ms | 1 | 0 | red |
| 2026-12-12 02:00 | 1,322 | 401 ms | 1,699 ms | 0 | 0 | red |
| 2026-12-12 03:00 | 864 | 393 ms | 1,600 ms | 3 | 0 | red |
| 2026-12-12 04:00 | 1,176 | 452 ms | 1,958 ms | 2 | 0 | red |
| 2026-12-12 05:00 | 964 | 399 ms | 1,717 ms | 1 | 0 | red |
| 2026-12-12 06:00 | 1,807 | 561 ms | 2,958 ms | 10 | 0 | red |
| 2026-12-12 07:00 | 2,669 | 1,644 ms | 14,061 ms | 388 | 0 | red |
| 2026-12-12 08:00 | 3,237 | 725 ms | 4,502 ms | 40 | 0 | red |
| 2026-12-12 09:00 | 2,375 | 871 ms | 5,950 ms | 71 | 0 | red |
| 2026-12-12 10:00 | 2,338 | 649 ms | 5,120 ms | 68 | 1 | red |
| 2026-12-12 11:00 | 1,428 | 564 ms | 2,549 ms | 10 | 0 | red |
| 2026-12-12 12:00 | 1,444 | 479 ms | 2,688 ms | 9 | 0 | red |
| 2026-12-12 13:00 | 1,316 | 667 ms | 3,300 ms | 7 | 0 | red |
| 2026-12-12 14:00 | 2,691 | 520 ms | 2,380 ms | 2 | 0 | red |
| 2026-12-12 15:00 | 2,673 | 580 ms | 2,740 ms | 14 | 0 | red |
| 2026-12-12 16:00 | 2,511 | 537 ms | 2,720 ms | 19 | 0 | red |
| 2026-12-12 17:00 | 2,375 | 614 ms | 3,257 ms | 11 | 0 | red |
| 2026-12-12 18:00 | 2,332 | 601 ms | 2,789 ms | 9 | 0 | red |
| 2026-12-12 19:00 | 1,937 | 751 ms | 4,641 ms | 24 | 0 | red |
| 2026-12-12 20:00 | 2,341 | 618 ms | 5,703 ms | 52 | 0 | red |
| 2026-12-12 21:00 | 1,550 | 496 ms | 2,118 ms | 0 | 0 | red |
| 2026-12-12 22:00 | 1,371 | 521 ms | 2,515 ms | 0 | 0 | red |
| 2026-12-12 23:00 | 1,250 | 503 ms | 2,501 ms | 0 | 0 | red |
| 2026-12-13 00:00 | 912 | 441 ms | 1,991 ms | 0 | 0 | red |
| 2026-12-13 01:00 | 2,032 | 813 ms | 4,193 ms | 10 | 0 | red |
| 2026-12-13 02:00 | 1,440 | 575 ms | 2,988 ms | 3 | 0 | red |
| 2026-12-13 03:00 | 683 | 657 ms | 3,185 ms | 1 | 0 | red |
| 2026-12-13 04:00 | 256 | 606 ms | 2,798 ms | 0 | 0 | red |
| 2026-12-13 05:00 | 1,603 | 660 ms | 3,410 ms | 5 | 0 | red |
| 2026-12-13 06:00 | 2,019 | 912 ms | 3,842 ms | 5 | 0 | red |
| 2026-12-13 07:00 | 1,340 | 846 ms | 3,576 ms | 4 | 0 | red |
| 2026-12-13 08:00 | 1,340 | 657 ms | 3,199 ms | 1 | 0 | red |
| 2026-12-13 09:00 | 675 | 514 ms | 2,681 ms | 2 | 0 | red |
| 2026-12-13 10:00 | 0 | no hook | no hook | 0 | 0 | no hook |
| 2026-12-13 11:00 | 1 | 19,276 ms | 19,276 ms | 1 | 0 | red |
| 2026-12-13 12:00 | 0 | no hook | no hook | 0 | 0 | no hook |
| 2026-12-13 13:00 | 0 | no hook | no hook | 0 | 0 | no hook |
| 2026-12-13 14:00 | 0 | no hook | no hook | 0 | 0 | no hook |
| 2026-12-13 15:00 | 0 | no hook | no hook | 0 | 0 | no hook |
| 2026-12-13 16:00 | 0 | no hook | no hook | 0 | 0 | no hook |
| 2026-12-13 17:00 | 265 | 453 ms | 3,659 ms | 3 | 3 | red |
| 2026-12-13 18:00 | 1,640 | 969 ms | 4,422 ms | 7 | 0 | red |
| 2026-12-13 19:00 | 1,931 | 725 ms | 3,758 ms | 7 | 0 | red |
| 2026-12-13 20:00 | 1,982 | 711 ms | 3,494 ms | 5 | 0 | red |
| 2026-12-13 21:00 | 1,171 | 668 ms | 3,868 ms | 4 | 0 | red |
| 2026-12-13 22:00 | 823 | 493 ms | 2,314 ms | 0 | 0 | red |
| 2026-12-13 23:00 | 1,439 | 751 ms | 3,424 ms | 1 | 0 | red |
| 2026-12-14 00:00 | 1,440 | 667 ms | 3,188 ms | 4 | 0 | red |
| 2026-12-14 01:00 | 2,260 | 795 ms | 3,727 ms | 4 | 0 | red |
| 2026-12-14 02:00 | 2,403 | 1,101 ms | 4,371 ms | 8 | 0 | red |
| 2026-12-14 03:00 | 1,442 | 1,176 ms | 4,639 ms | 7 | 0 | red |
| 2026-12-14 04:00 | 1,660 | 973 ms | 4,289 ms | 8 | 0 | red |
| 2026-12-14 05:00 | 2,361 | 1,690 ms | 6,086 ms | 52 | 0 | red |
| 2026-12-14 06:00 | 1,896 | 2,724 ms | 7,845 ms | 86 | 0 | red |
| 2026-12-14 07:00 | 2,261 | 1,367 ms | 6,126 ms | 46 | 0 | red |
| 2026-12-14 08:00 | 2,082 | 893 ms | 4,423 ms | 11 | 0 | red |
| 2026-12-14 09:00 | 2,113 | 3,596 ms | 11,949 ms | 340 | 0 | red |
| 2026-12-14 10:00 | 2,367 | 2,796 ms | 11,567 ms | 256 | 1 | red |
| 2026-12-14 11:00 | 1,979 | 3,159 ms | 9,738 ms | 177 | 1 | red |
| 2026-12-14 12:00 | 1,539 | 2,184 ms | 8,130 ms | 81 | 0 | red |
| 2026-12-14 13:00 | 2,455 | 4,006 ms | 11,725 ms | 419 | 0 | red |
| 2026-12-14 14:00 | 876 | 846 ms | 6,360 ms | 26 | 0 | red |
| 2026-12-14 15:00 | 192 | 418 ms | 2,293 ms | 0 | 0 | red |
| 2026-12-14 16:00 | 226 | 372 ms | 2,529 ms | 0 | 0 | red |
| 2026-12-14 17:00 | 422 | 410 ms | 2,778 ms | 0 | 0 | red |
| 2026-12-14 18:00 | 250 | 497 ms | 2,352 ms | 0 | 0 | red |
| 2026-12-14 19:00 | 266 | 492 ms | 2,480 ms | 0 | 0 | red |
| 2026-12-14 20:00 | 742 | 682 ms | 5,205 ms | 9 | 0 | red |
| 2026-12-14 21:00 | 478 | 733 ms | 4,277 ms | 5 | 0 | red |
| 2026-12-14 22:00 | 582 | 826 ms | 4,582 ms | 6 | 0 | red |
| 2026-12-14 23:00 | 523 | 2,114 ms | 6,412 ms | 16 | 0 | red |
| 2026-12-15 00:00 | 478 | 950 ms | 4,573 ms | 3 | 0 | red |
| 2026-12-15 01:00 | 227 | 480 ms | 3,112 ms | 0 | 0 | red |
| 2026-12-15 02:00 | 289 | 492 ms | 2,555 ms | 0 | 0 | red |
| 2026-12-15 03:00 | 58 | 1,232 ms | 3,988 ms | 0 | 0 | red |
| 2026-12-15 04:00 | 74 | 601 ms | 2,537 ms | 0 | 0 | red |
| 2026-12-15 05:00 | 97 | 748 ms | 3,327 ms | 0 | 0 | red |
| 2026-12-15 06:00 | 904 | 2,246 ms | 7,722 ms | 38 | 0 | red |
| 2026-12-15 07:00 | 1,826 | 5,774 ms | 14,841 ms | 521 | 0 | red |
| 2026-12-15 08:00 | 2,464 | 2,269 ms | 10,200 ms | 230 | 0 | red |
| 2026-12-15 09:00 | 2,160 | 3,647 ms | 11,106 ms | 337 | 0 | red |

## Every laptop event

Restarts, self-endings, reboots, pauses, builds and machine-load readings from our run log, in laptop time.

| When (laptop time) | Kind | What happened |
| --- | --- | --- |
| 2026-11-30 20:05 | build or pack change | Build 28 serves on the laptop (before the window: the build of 1 December to 12 December 20:34). |
| 2026-12-01 01:48 to 02:34 | restart by us | Restart on a busy thread after two status readings went unanswered (01:42:20, 01:47:52); the hour to 01:55 read a median of 11.5 s and the daemon's working set 5,256 MB. The log entry gives no minute for the restart; the hours to 03:00 stayed at 10 s medians. |
| 2026-12-01 03:16 | reboot | Windows Update restarted the laptop; every process we ran stopped until we came back at 05:51. The reboot cleared the long stall; the 04:00 hour has no hook. |
| 2026-12-01 10:02 | restart by us | Restart on a busy thread after the hour to 09:55 passed our alarm line. |
| 2026-12-01 13:31 | restart by us | Restart on a busy thread, the window 13:20 to 13:30 at a median of 1,774 ms. |
| 2026-12-01 15:51 | restart by us | Restart on a busy thread: profile at 15:51:46, idle 1.1%, 73.3% in process starts, Git once per worktree. |
| 2026-12-01 21:58 | restart by us | Restart on a busy thread: the hour to 21:55 read a median of 3,894 ms and 1,058 hooks at 8 s or more. |
| 2026-12-01 22:10 | machine load | The whole machine loaded after the restart: a bare node start took 1,170 ms against 81 to 92 ms earlier that day; three headless Edge processes of a video recording among the load. |
| 2026-12-02 00:59 | restart by us | Stall three hours after the 21:58 restart; sampled and restarted. |
| 2026-12-02 04:40 | restart by us | Stall 04:29 to 04:39; sample 4.4% idle, 59.3% in process starts under #recordWorktree; restarted. |
| 2026-12-02 06:58 | restart by us | Stall at 06:54, 'Kernel request timed out' at 30 to 38 s; sample at 06:57:55, 0.7% idle; restarted. |
| 2026-12-02 08:41 | restart by us | Stall at 08:34; sample 0.0% idle, 98.3% under #rereadMissingTexts; restarted. |
| 2026-12-02 09:54 | restart by us | Stall at 09:46; sample 0.0% idle, 98.6% under #recordWorktree; restarted. |
| 2026-12-02 11:06 | restart by us | Stall 10:58 to 11:04; sample 0.0% idle under recordStartedWorktree; restarted. |
| 2026-12-02 12:11 | machine load | One of our repositories on the laptop held 316 worktrees, made by our own automation, and every catalog refresh resolved each one. |
| 2026-12-02 12:17 | restart by us | The eighth stall of the day, 12:11 to 12:16; sample 0.0% idle; restarted. |
| 2026-12-02 12:55 | machine load | Our cleanup job cut that repository from 316 worktrees to 186. |
| 2026-12-02 14:44 | restart by us | The tenth stall of the day; profile at 14:43:43, idle 0.0%; restarted. |
| 2026-12-02 15:55 | restart by us | The eleventh stall of the day; profile at 15:54:34, idle 0.0%; restarted. |
| 2026-12-02 18:24 | restart by us | The thirteenth stall of the day (the twelfth was at 17:06); profile at 18:23:38; restarted. |
| 2026-12-02 19:32 | restart by us | The fourteenth stall of the day; 97.1% under refreshCodeRules > refreshAll > #recordWorktree; restarted. |
| 2026-12-02 20:41 | restart by us | The fifteenth stall of the day; profile at 20:40:26; restarted. |
| 2026-12-02 21:51 | restart by us | The sixteenth stall of the day; restarted. |
| 2026-12-02 23:03 | restart by us | The seventeenth stall of the day, 72 minutes after the last restart; restarted. |
| 2026-12-03 00:15 | restart by us | The eighteenth stall; thread busy in realpath; new daemon. |
| 2026-12-03 02:48 | restart by us | The twentieth stall; restarted. |
| 2026-12-03 03:59 | restart by us | The twenty-first stall; restarted. |
| 2026-12-03 06:17 | restart by us | The twenty-third stall; restarted. |
| 2026-12-03 08:05 | restart by us | The twenty-fourth stall, 70% in process starts under the catalog refresh; restarted. |
| 2026-12-03 08:20 to 08:42 | sleep or pause | We put the laptop to sleep; the daemon kept its pid and answered after the wake. |
| 2026-12-03 09:02 | restart by us | The twenty-fifth stall reading after the wake (hour to 08:55 at 2,462 ms); restarted. |
| 2026-12-03 12:00 | restart by us | Restart on a busy thread, 73% in process starts under the whole-catalog refresh. |
| 2026-12-03 12:47 | machine load | Thread free, yet a bare node start took 4.4 s: 192 python, 196 bash and 28 node processes at 45% CPU. |
| 2026-12-03 16:45 | machine load | 188 python, 191 bash and 26 node processes at 71% CPU; about 150 belong to our own automation, waiting on other machines. |
| 2026-12-04 04:31 | daemon ended by itself | The daemon reached 5,885 MB and was replaced by itself; 19 hook events failed around it. |
| 2026-12-04 10:22 | restart by us | Restart on a busy thread; the hour to 10:55 had 13 failed hooks. |
| 2026-12-04 13:50 | restart by us | Second restart of the day, 91.1% in process starts; after it the thread read free while hooks waited on 157 bash, 140 python and 109 console-host processes. |
| 2026-12-04 16:25 | machine load | After our automation slowed down, the hour from 16:25 read 1,858 ms, the first under our 2 s alarm line since 11:55. |
| 2026-12-04 23:03 | restart by us | Restart on a busy thread before the hour's trigger, the day's third. |
| 2026-12-04 23:58 | daemon ended by itself | 55 minutes after the restart the daemon jumped past 7,000 MB (7,401 MB sampled) and was replaced by itself, just before midnight. |
| 2026-12-05 01:58 | restart by us | Restart on a busy thread by a wider stall rule. |
| 2026-12-05 07:07 | machine load | Thread free (77.1% idle); the laptop ran 915 processes (147 bash, 130 python, 105 console hosts) at 47% CPU, most other projects' jobs. |
| 2026-12-05 07:41 | restart by us | Restart on a busy thread, 67.3% in process starts. |
| 2026-12-05 11:59 | restart by us | Restart on a busy thread, 53.9% in process starts. |
| 2026-12-05 14:59 | restart by us | Restart on a busy thread in lstat and fileStamp (the file walks). |
| 2026-12-05 19:58 | restart by us | Restart on a busy thread, 43.6% in process starts. |
| 2026-12-05 23:59 | restart by us | Restart on a busy thread, 63.2% in process starts. |
| 2026-12-06 06:41 | restart by us | Restart on a busy thread after two unanswered status readings (06:30, 06:35), 52.4% in process starts. |
| 2026-12-06 11:03 | machine load | Thread free (91.3% idle); the laptop held 235 python, 175 bash and 131 console-host processes, the Python ones mostly our own automation. |
| 2026-12-06 18:00 | machine load | 212 python, 174 bash and 129 console hosts at 62% CPU: our own automation, which we were moving to another machine. |
| 2026-12-06 19:30 | daemon ended by itself | Near 19:30 the daemon reached 4,633 MB and a new one took its place by itself. |
| 2026-12-06 20:05 | restart by us | Restart on a busy thread, 74.0% in process starts. |
| 2026-12-06 20:59 | restart by us | Second restart in 54 minutes; the hour to 20:55 read a median of 16,245 ms. |
| 2026-12-07 02:19 | machine load | Our automation's dispatcher moved off the laptop; about 18 of its started jobs still ran from the laptop. |
| 2026-12-07 05:28 | machine load | Our automation's jobs had all left the laptop. |
| 2026-12-07 05:36 | build or pack change | The laptop's language packs moved from 0.1.x to 0.2.0 by our choice. |
| 2026-12-07 05:42 | restart by us | Restart on a busy thread, 0.0% idle, 92.7% in process starts. |
| 2026-12-07 08:00 | machine load | Hour to 07:55 at 6,163 ms with the thread free (74.3% idle); 156 bash and 113 python processes at 15% CPU, 98 of the bash ones login shells started by Claude sessions, some since 3 December. |
| 2026-12-07 11:50 to 11:58 | reboot | We paused and rebooted the laptop; the daemon came back by itself. One log says near 11:50, another near 11:58. The 12:00 hour then held 13,117 hooks as every session restarted. |
| 2026-12-08 03:10 | daemon ended by itself | The daemon replaced itself at 5,848 MB; the next tool events were served with nothing typed. |
| 2026-12-08 09:34 to 11:03 | sleep or pause | We paused laptop work for a reboot that did not happen (boot time unchanged); the 10:00 hour has no hook. |
| 2026-12-09 08:57 | daemon ended by itself | The daemon ended by itself at 08:57:52 after its working set went from 2,889 to 5,275 MB in under two minutes. |
| 2026-12-09 11:16 | daemon ended by itself | The daemon ended at 11:16:13 of JavaScript heap exhaustion and came back at the next hook. |
| 2026-12-09 15:45 | daemon ended by itself | The daemon ended a third time at 15:45:41 at 4,428 MB. |
| 2026-12-09 19:11 | restart by us | Restart on a busy thread after the hour to 18:55 read 2,249 ms. |
| 2026-12-09 20:29 | daemon ended by itself | The daemon ended a fourth time, 78 minutes after the restart, its working set from 1.1 to 5.1 GB. |
| 2026-12-09 22:55 to 23:55 | daemon ended by itself | The daemon ended a sixth time on 9 December (working set to 5,104 MB); the log entry names the hour, not the minute. The fifth end is not in the log entries read. |
| 2026-12-09 23:55 to 2026-12-10 00:55 | daemon ended by itself | The daemon ended by itself once more (working set to 5,302 MB), the first time on 10 December. |
| 2026-12-10 07:11 | restart by us | Two status readings unanswered (06:59:37, 07:05:08) while our cleanup job removed about 390 of the repository's 457 worktrees; restarted. 71 worktrees remained. |
| 2026-12-10 15:13 | finding | Hooks slowed five hours running with the thread busy in a cost main no longer pays; no restart. |
| 2026-12-10 19:01 | restart by us | Restart on the stall rule; the 18:58 profile read 52% busy, 11.6% in locateInGit under refreshAll. |
| 2026-12-10 19:12 | finding | Issue #1592 filed: the daemon starts Git twice a second for a removed worktree of an unended session. |
| 2026-12-11 16:23 | restart by us | Two status readings unanswered (16:09:15, 16:14:25); sample 14.0% idle, 72.8% in Git starts under locatedByGit, #1592's cause, fixed on main by #1602 but not in build 28. |
| 2026-12-12 07:46 | restart by us | Two status readings unanswered (07:35:13, 07:40:19) on a 15-hour-old daemon; 46.6% in process starts. |
| 2026-12-12 10:55 to 11:55 | daemon ended by itself | The working set dropped to 672 MB: the daemon replaced itself in the hour. |
| 2026-12-12 19:30 | build or pack change | We chose to install build 30 on the laptop that night, with seven slow Node rules on Log. |
| 2026-12-12 20:34 | build or pack change | Build 30 serves on the laptop (one daemon, pid 59088) after a database upgrade of about six minutes (20:26 to 20:32). |
| 2026-12-12 21:55 | finding | Build 30's first whole hour (20:55 to 21:55): 1,661 hooks, median 496 ms, p95 2,110 ms, none at 8 s or more, none failed, working set about 1 GB. |
| 2026-12-13 09:15 | sleep or pause | We paused all work: a power outage brought down several machines. |
| 2026-12-13 17:48 | sleep or pause | We resumed work; every test machine answered and the laptop's daemon served. |
| 2026-12-14 05:36 | machine load | The median alarm fired (05:36 at 2,040 ms, 05:45 at 2,707 ms) with the daemon's thread 91.7% idle: 160 Python processes (62 of them MCP servers of 15 Claude sessions), 139 bash, 152 console hosts, the search indexer and Defender near a core each. |
| 2026-12-14 07:07 | restart by us | Restart on a busy thread at build 30 (pid 59088 to 10752), the thread in the checkout owner lookup and rereads of missing source texts. |
| 2026-12-14 10:04 | restart by us | Restart on a busy thread: the hour to 09:55 read 3,204 ms; 27.1% in the checkout router's owner lookup. |
| 2026-12-14 11:26 | restart by us | Two status readings unanswered (11:16:00, 11:21:35); the thread in the catalog's worktree refresh and the code-rule walk. |
| 2026-12-14 14:01 | restart by us | Restart on a busy thread: 62.8% in the catalog's worktree refresh; the hour to 13:55 read 3,838 ms. |
| 2026-12-14 23:57 | finding | The hour 22:55 to 23:55 passed the stall line (2,023 ms) with the daemon 99.0% idle: the wait is the hook processes' own start, which #1641 removes. No restart. |
| 2026-12-15 08:05 | restart by us | Restart on a busy thread: the hour to 07:55 read 5,678 ms and 499 hooks at 8 s or more; the thread in the code-rule refresh's file reads (realpath 20.1%, existsSync 10.9%, readFileUtf8 10.8%). |

## Our merged pull requests

71 pull requests merged from 1 to 15 December, by UTC day, then one row each.

| Day (UTC) | Merged | Pull requests |
| --- | ---: | --- |
| 2026-12-01 | 10 | #1266, #1276, #1278, #1287, #1286, #1229, #1270, #1297, #1275, #1323 |
| 2026-12-02 | 22 | #1334, #1335, #1332, #1336, #1337, #1342, #1343, #1347, #1348, #1351, #1358, #1365, #1366, #1368, #1360, #1364, #1373, #1370, #1380, #1371, #1362, #1385 |
| 2026-12-03 | 8 | #1379, #1397, #1403, #1404, #1405, #1375, #1406, #1408 |
| 2026-12-04 | 1 | #1359 |
| 2026-12-05 | 0 |  |
| 2026-12-06 | 0 |  |
| 2026-12-07 | 0 |  |
| 2026-12-08 | 4 | #1447, #1449, #1516, #1515 |
| 2026-12-09 | 4 | #1539, #1450, #1524, #1538 |
| 2026-12-10 | 7 | #1451, #1448, #1514, #1491, #1327, #1527, #1572 |
| 2026-12-11 | 5 | #1602, #1606, #1594, #1622, #1627 |
| 2026-12-12 | 1 | #1634 |
| 2026-12-13 | 2 | #1657, #1662 |
| 2026-12-14 | 7 | #1664, #1611, #1663, #1637, #1528, #1635, #1560 |
| 2026-12-15 | 0 |  |

| Pull request | Merged (UTC) | Area | Title |
| --- | --- | --- | --- |
| #1266 | 2026-12-01 | Docs | Docs: a rubric says what a pull request built by a coding agent shows before review |
| #1276 | 2026-12-01 | Sessions | Sessions: a held ask whose client is gone leaves nothing behind in the daemon |
| #1278 | 2026-12-01 | Tests | Tests: History by session cases pass when the transcript draws after the cards |
| #1287 | 2026-12-01 | Tests | Tests: a browser case no longer fails on a poll still in its page's route as it ends |
| #1286 | 2026-12-01 | Docs | Docs: the reference says a node:v8 copy is written for every event |
| #1229 | 2026-12-01 | Repositories | Repositories: a clone whose id file cannot be read is named as that, not as stopped or as a new repository |
| #1270 | 2026-12-01 | Tests | Tests: the Windows TLS refusal cases decide by what the start says and does, not by how long a busy machine takes |
| #1297 | 2026-12-01 | Tests | Tests: the updatePacks case sees each install the stand-in npm makes |
| #1275 | 2026-12-01 | Scrub | Scrub: a damaged audit no longer stops rerail scrub |
| #1323 | 2026-12-01 | Docs | Docs: the threat model and privacy page say a rule's own text is stored as written |
| #1334 | 2026-12-02 | Tests | Tests: the file-replace give-up case counts the removal's waits, so a busy Windows runner's late timers do not fail it |
| #1335 | 2026-12-02 | Scrub | Scrub: a token held as a key or repeated key is redacted |
| #1332 | 2026-12-02 | Tests | Tests: the secret scrubber's linear-time cases count backtracks, so a busy runner cannot fail them |
| #1336 | 2026-12-02 | Tests | Tests: seven Claude Code hook cases no longer fail when a check takes 1 to 15 seconds |
| #1337 | 2026-12-02 | Scrub | Scrub: a work link's URL is stored with its secrets redacted |
| #1342 | 2026-12-02 | Tests | Tests: the mocked removal give-up cases fail at once, rather than hang their worker, when the removal never gives up |
| #1343 | 2026-12-02 | Docs | Docs: the in-session page says what a session's end does with the steers it owes |
| #1347 | 2026-12-02 | Tests | Tests: the launcher read case decides by the waits its reads set, not by a 3 s bound |
| #1348 | 2026-12-02 | Tests | Tests: the pipelined cut-off case steps the close's looks and reads which one cuts the request off |
| #1351 | 2026-12-02 | Tests | Tests: the status-line budget case reads the process that holds the output, not a 5 s bound |
| #1358 | 2026-12-02 | Tests | Tests: two .rerail pack rules cases no longer fail when a check takes 1 to 15 seconds |
| #1365 | 2026-12-02 | Tests | Tests: the test-selection cases that read the whole repository are decided by the script's full answer, not a time limit |
| #1366 | 2026-12-02 | Scrub | Scrub: rerail feedback reasons are scrubbed of secrets |
| #1368 | 2026-12-02 | Tests | Tests: the daemon's MCP tools case no longer spends most of its 5 s compiling checks for tools it never calls |
| #1360 | 2026-12-02 | Sessions | Sessions: a ledger line that is no JSON no longer stops its session after a restart |
| #1364 | 2026-12-02 | Cursor | Cursor: a damaged transcript line no longer stops recording the session |
| #1373 | 2026-12-02 | Rule packs | Rule packs: a broken installed-packs list is named without its text |
| #1370 | 2026-12-02 | Cursor | Cursor: a damaged transcript position file no longer stops recording the session |
| #1380 | 2026-12-02 | Docs | Docs: the in-session page says a session's end stops its running checks, which record no finding |
| #1371 | 2026-12-02 | Dashboard | Dashboard: Steered means a steer reached the coding agent |
| #1362 | 2026-12-02 | Scrub | Scrub: a password in escaped quotes is redacted in the session ledger |
| #1385 | 2026-12-02 | Scrub | Scrub: a value stored as another type no longer stops rerail scrub |
| #1379 | 2026-12-03 | Dashboard | Dashboard: a feedback note goes on the steer it answers, not on a later check that had not reached the agent |
| #1397 | 2026-12-03 | Tests | Tests: the Claude Code hook cases no longer miss a steer that rides the next edit's PreToolUse answer |
| #1403 | 2026-12-03 | Tests | Tests: the code-rule bridge case of a worktree added again passes when another session's walk reads the new worktree |
| #1404 | 2026-12-03 | MCP | MCP: the daemon writes each tool's listing once, not at every tools/list |
| #1405 | 2026-12-03 | Hooks | Hooks: a held-steers file that does not parse no longer stops steers |
| #1375 | 2026-12-03 | Steering | Steering: a steer that comes after its edit's answer is led as a late steer |
| #1406 | 2026-12-03 | Daemon | Daemon: an MCP client whose tool listing held it past 6 s still gets its next answer |
| #1408 | 2026-12-03 | Storage | Storage: a damaged stored list or setting is named without its text |
| #1359 | 2026-12-04 | Storage | Storage: commands keep the Rerail home and its rule files private |
| #1447 | 2026-12-08 | Scrub | Scrub: a secret under any key a store does not keep is redacted in findings, ledger lines and held steers |
| #1449 | 2026-12-08 | Hooks | Hooks: a damaged file kept between hooks costs only its entries |
| #1516 | 2026-12-08 | Rule packs | Rule packs: report missing targets when removing packs |
| #1515 | 2026-12-08 | CI | CI: catch pack version mismatches on the Release pull request |
| #1539 | 2026-12-09 | Tests | Tests: ask a restarted daemon on a connection of its own |
| #1450 | 2026-12-09 | Writing files | Writing files: a crash no longer leaves the clone's id file or rerail update's lock empty |
| #1524 | 2026-12-09 | Scrub | Scrub: keep readable ledger records that resemble padding |
| #1538 | 2026-12-09 | Refusals | Refusals: state the socket limit or duplicate clause ID |
| #1451 | 2026-12-10 | CI | CI: Test selection releases its build process when its builds end |
| #1448 | 2026-12-10 | MCP | MCP: The TypeScript SDK client has less to compile when listing tools |
| #1514 | 2026-12-10 | CI | CI: Dependency audit covers standalone Rust builds |
| #1491 | 2026-12-10 | CI | CI: refresh the unit test timing table and fix its generator |
| #1327 | 2026-12-10 | Daemon | Daemon: an error in the control timer or the idle sweep no longer crashes the daemon with every session in it |
| #1527 | 2026-12-10 | Daemon | Daemon: refuse unusable TLS pipes at startup |
| #1572 | 2026-12-10 | Daemon | Daemon: keep relative file paths without their checkout prefixes |
| #1602 | 2026-12-11 | Daemon | Daemon: a removed worktree no longer starts Git twice a second |
| #1606 | 2026-12-11 | Daemon | Daemon: use less memory for active linked worktrees |
| #1594 | 2026-12-11 | Codex | Codex: run the installer in PowerShell on Windows |
| #1622 | 2026-12-11 | Hooks | Hooks: skip session file work when the daemon answers an idle tool call |
| #1627 | 2026-12-11 | Tests | Tests: OMP's reattach tests pass when daemon lookup is slow |
| #1634 | 2026-12-12 | Tests | Tests: daemon tests pass with a 28 to 35-byte TMPDIR |
| #1657 | 2026-12-13 | Tests and scripts | Tests and scripts: keep working when the process list exceeds 1 MiB |
| #1662 | 2026-12-13 | Rule checks | Rule checks: reuse compiled file patterns across rules |
| #1664 | 2026-12-14 | Rule checks | Rule checks: keep fewer old results in memory across edits |
| #1611 | 2026-12-14 | Hooks | Hooks: skip daemon record reads when no untaken event is listed |
| #1663 | 2026-12-14 | Daemon | Daemon: keep fewer files open when you use many checkouts |
| #1637 | 2026-12-14 | Claude Code status | Claude Code status: skip finished sessions without files |
| #1528 | 2026-12-14 | Dashboard | Dashboard: Log only, Steered and Declined each mean one thing |
| #1635 | 2026-12-14 | Linked worktrees | Linked worktrees: scans and resumed sessions wait less on the Git folder lookup |
| #1560 | 2026-12-14 | Rules | Rules: say when a stored rule cannot run |

## Every load run and empty night

Each run has a row per agent. 'Breaks steered in the edit's own answer' gives the count, then how many were never steered.

| Night | Run | Agent | Median | p95 | Floor | Limit | Breaks steered in the edit's own answer | Judged, or why not |
| --- | --- | --- | ---: | ---: | ---: | ---: | --- | --- |
| 2026-12-04 | no run |  |  |  |  |  |  | build 28 against build 29, Windows 11: build 28's run did not start (its wait for a quiet machine ended at 3,072 s); build 29's 20-minute run passed the five load figures, but 19 of 32 turn ends waited about 15 s |
| 2026-12-06 | cp-py020-1341 | Claude Code | not read | not read | not read | not read | not read | no summary.json or cell.json in the half's folder |
| 2026-12-06 | cp-py020-1341 | Codex | not read | not read | not read | not read | not read | no summary.json or cell.json in the half's folder |
| 2026-12-07 | c1-w-328864ac-1207 | Claude Code | 266 ms | 613 ms | 109 ms | 609 ms | 0 of 32 (32 never) | codex-cli: sent calls differ from the script; codex-cli: real session or credential cleanup not proved; claude-code: real session or credential cleanup not proved; machine not alone (work not ours up to 110% of a core; a load starts under 50%) |
| 2026-12-07 | c1-w-328864ac-1207 | Codex | 589 ms | 1,566 ms | 385 ms | 885 ms | 0 of 32 (32 never) | codex-cli: sent calls differ from the script; codex-cli: real session or credential cleanup not proved; claude-code: real session or credential cleanup not proved; machine not alone (work not ours up to 110% of a core; a load starts under 50%) |
| 2026-12-07 | c1-l-328864ac-1207 | Claude Code | not read | not read | not read | not read | not read | no summary.json or cell.json in the half's folder |
| 2026-12-07 | c1-l-328864ac-1207 | Codex | not read | not read | not read | not read | not read | no summary.json or cell.json in the half's folder |
| 2026-12-07 | cp-py020-1207b | Claude Code | 232 ms | 555 ms | 116 ms | 616 ms | 0 of 32 (32 never) | codex-cli: sent calls differ from the script; codex-cli: real session or credential cleanup not proved; claude-code: real session or credential cleanup not proved; machine not alone (work not ours up to 62% of a core; a load starts under 50%) |
| 2026-12-07 | cp-py020-1207b | Codex | 470 ms | 966 ms | 378 ms | 878 ms | 0 of 32 (32 never) | codex-cli: sent calls differ from the script; codex-cli: real session or credential cleanup not proved; claude-code: real session or credential cleanup not proved; machine not alone (work not ours up to 62% of a core; a load starts under 50%) |
| 2026-12-07 | cp-all020-1207 | Claude Code | 219 ms | 453 ms | 110 ms | 610 ms | 0 of 32 (32 never) | codex-cli: real session or credential cleanup not proved; claude-code: real session or credential cleanup not proved; machine not alone (work not ours up to 77% of a core; a load starts under 50%) |
| 2026-12-07 | cp-all020-1207 | Codex | 455 ms | 1,034 ms | 375 ms | 875 ms | 0 of 32 (32 never) | codex-cli: real session or credential cleanup not proved; claude-code: real session or credential cleanup not proved; machine not alone (work not ours up to 77% of a core; a load starts under 50%) |
| 2026-12-08 | c1-w-328864ac-1208d | Claude Code | 268 ms | 723 ms | 109 ms | 609 ms | 0 of 21 (16 never) | codex-cli: sent calls differ from the script; codex-cli: real session or credential cleanup not proved; claude-code: sent calls differ from the script; machine not alone (work not ours up to 116% of a core; a load starts under 50%) |
| 2026-12-08 | c1-w-328864ac-1208d | Codex | 593 ms | 1,508 ms | 376 ms | 876 ms | 0 of 21 (21 never) | codex-cli: sent calls differ from the script; codex-cli: real session or credential cleanup not proved; claude-code: sent calls differ from the script; machine not alone (work not ours up to 116% of a core; a load starts under 50%) |
| 2026-12-08 | c1-l-328864ac-1208d | Claude Code | not read | not read | not read | not read | not read | codex-cli: job client configuration missing; claude-code: job client configuration missing |
| 2026-12-08 | c1-l-328864ac-1208d | Codex | not read | not read | not read | not read | not read | codex-cli: job client configuration missing; claude-code: job client configuration missing |
| 2026-12-09 | c1-w-328864ac-1209 | Claude Code | 268 ms | 753 ms | 112 ms | 612 ms | 0 of 21 (19 never) | codex-cli: sent calls differ from the script; codex-cli: real session or credential cleanup not proved; claude-code: sent calls differ from the script; machine not alone (work not ours up to 77% of a core; a load starts under 50%) |
| 2026-12-09 | c1-w-328864ac-1209 | Codex | 589 ms | 1,487 ms | 387 ms | 887 ms | 0 of 21 (21 never) | codex-cli: sent calls differ from the script; codex-cli: real session or credential cleanup not proved; claude-code: sent calls differ from the script; machine not alone (work not ours up to 77% of a core; a load starts under 50%) |
| 2026-12-09 | no run |  |  |  |  |  |  | a confirming run and the Linux run: the confirming run did not start (another project's job held the load machine); the Linux run was skipped (it needs 3,900 s, and the window ended near 03:00) |
| 2026-12-10 | no run |  |  |  |  |  |  | Windows run: waited 1,576 s and ended unstarted: our own test suites held the load machine at 2 to 6 cores |
| 2026-12-11 | no run |  |  |  |  |  |  | Windows run: not started: the machine became free at 03:00 and a run of both agents needs 9,240 s; a busy-Windows comparison for #994 took the window |
| 2026-12-12 | c1-w-328864ac-1212 | Claude Code | 284 ms | 768 ms | 111 ms | 611 ms | 0 of 21 (21 never) | codex-cli: exact fixture write not proved; codex-cli: separate fixture read-back not proved; machine not alone (work not ours up to 62% of a core; a load starts under 50%) |
| 2026-12-12 | c1-w-328864ac-1212 | Codex | 564 ms | 1,427 ms | 389 ms | 889 ms | 0 of 21 (21 never) | codex-cli: exact fixture write not proved; codex-cli: separate fixture read-back not proved; machine not alone (work not ours up to 62% of a core; a load starts under 50%) |
| 2026-12-13 | no run |  |  |  |  |  |  | Windows run: not started: Sunday's window was 7,200 s ending by 05:00, 2,040 s short of a run of both agents |
| 2026-12-14 | c1-w-7a224284-1214 | Claude Code | 298 ms | 819 ms | 117 ms | 617 ms | 0 of 21 (6 never) | Judged: failed |
| 2026-12-14 | c1-w-7a224284-1214 | Codex | 643 ms | 1,557 ms | 392 ms | 892 ms | 0 of 21 (4 never) | Judged: failed |
| 2026-12-15 | c1-l-7a224284-1215 | Claude Code | not read | not read | not read | not read | not read | codex-cli: job client configuration missing; claude-code: job client configuration missing |
| 2026-12-15 | c1-l-7a224284-1215 | Codex | not read | not read | not read | not read | not read | codex-cli: job client configuration missing; claude-code: job client configuration missing |
| 2026-12-15 | no run |  |  |  |  |  |  | Windows and Linux runs: measured nothing: the load machine's Linux job client configuration was missing |
