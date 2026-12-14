/**
 * The journey review of a journey's sandboxes: what its review data must not hold (`redact.ts`), each sandbox's
 * dashboard access token and its paths in both spellings (`/tmp` is `/private/tmp` on macOS), named `<sandbox>`, `~` and
 * `<repo>`, and the home folder of the computer the journeys run on, named `<home>`. A journey with two machines (a
 * teammate's, a second computer) redacts both sandboxes.
 */
import { existsSync, realpathSync } from "node:fs";
import { homedir } from "node:os";
import { accessTokenOf, type Sandbox } from "../support/sandbox.js";
import { journeyReview, type JourneyReview } from "./recorder.js";
import type { Redaction } from "./redact.js";

type Redacted = Pick<Sandbox, "root" | "home" | "repo" | "rerailHome">;

/** `path` as given, resolved, and resolved by the system (a Windows 8.3 short name in full). */
const spellings = (path: string): string[] => (existsSync(path) ? [...new Set([path, realpathSync(path), realpathSync.native(path)])] : [path]);

const named = (path: string, as: string) => spellings(path).map((spelling) => ({ path: spelling, as }));

/** What to remove for `sandboxes`: each one's token and paths, and this computer's home folder. */
export function sandboxRedaction(sandboxes: Redacted | readonly Redacted[]): Redaction {
  const each: readonly Redacted[] = Array.isArray(sandboxes) ? sandboxes : [sandboxes as Redacted];
  return {
    secrets: each.flatMap((sandbox) => accessTokenOf(sandbox.rerailHome) ?? []),
    // The longest path is replaced first (`redactText`), so a sandbox inside the home folder (Windows' temp) keeps its name.
    paths: [...each.flatMap((sandbox) => [...named(sandbox.root, "<sandbox>"), ...named(sandbox.home, "~"), ...named(sandbox.repo, "<repo>")]), ...named(homedir(), "<home>")],
  };
}

/**
 * The review of `journeyId` in the sandboxes `sandboxes()` gives once they are made, of the candidate whose core
 * `core()` names; both are read when a step is recorded, so the review can be made before the journey's set-up, and a
 * second machine's sandbox is redacted from the step after it is made. `record: false` runs the steps without recording
 * them, for a variant the review does not show.
 */
export function sandboxReview(journeyId: string, sandboxes: () => Redacted | readonly Redacted[], core: () => string, options: { record?: boolean } = {}): JourneyReview {
  return journeyReview(journeyId, { core, redaction: () => sandboxRedaction(sandboxes()), ...options });
}
