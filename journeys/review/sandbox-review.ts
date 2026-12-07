/**
 * The journey review of a journey's sandbox: what its review data must not hold (`redact.ts`), the dashboard's access
 * token and the sandbox's paths in both spellings (`/tmp` is `/private/tmp` on macOS), named `<sandbox>`, `~` and
 * `<repo>`.
 */
import { existsSync, realpathSync } from "node:fs";
import { accessTokenOf, type Sandbox } from "../support/sandbox.js";
import { journeyReview, type JourneyReview } from "./recorder.js";
import type { Redaction } from "./redact.js";

type Redacted = Pick<Sandbox, "root" | "home" | "repo" | "rerailHome">;

/** `path` as given, resolved, and resolved by the system (a Windows 8.3 short name in full). */
const spellings = (path: string): string[] => (existsSync(path) ? [...new Set([path, realpathSync(path), realpathSync.native(path)])] : [path]);

export function sandboxRedaction(sandbox: Redacted): Redaction {
  const token = accessTokenOf(sandbox.rerailHome);
  const named = (path: string, as: string) => spellings(path).map((spelling) => ({ path: spelling, as }));
  return {
    secrets: token === undefined ? [] : [token],
    paths: [...named(sandbox.root, "<sandbox>"), ...named(sandbox.home, "~"), ...named(sandbox.repo, "<repo>")],
  };
}

/**
 * The review of `journeyId` in the sandbox `sandbox()` gives once it is made, of the candidate whose core `core()` names;
 * both are read when a step is recorded, so the review can be made before the journey's set-up. `record: false` runs the
 * steps without recording them, for a variant the review does not show.
 */
export function sandboxReview(journeyId: string, sandbox: () => Redacted, core: () => string, options: { record?: boolean } = {}): JourneyReview {
  return journeyReview(journeyId, { core, redaction: () => sandboxRedaction(sandbox()), ...options });
}
