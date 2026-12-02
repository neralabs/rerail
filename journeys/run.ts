/**
 * `npm run journeys -- [--core <published version | next>] [--agent] [<vitest arguments>]`: runs the release journeys
 * (vitest.journeys.config.ts) on the candidate set of a core version npm has published. `--core` sets
 * `RERAIL_JOURNEY_CORE` (core's `next` when neither is given); `--agent` sets `RERAIL_JOURNEY_AGENT=1`, which runs the
 * agent tier too. Everything else goes to vitest as it is.
 *
 * A local tarball is refused: it has no registry signatures, so the managed install's `npm audit signatures` step would
 * refuse it, and getting past that would test another install path than the one people take.
 */
import { spawnSync } from "node:child_process";
import { createRequire } from "node:module";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

/** What one run needs: the variables `--core` and `--agent` set, and the arguments vitest gets. */
export interface JourneyRun {
  env: Record<string, string>;
  vitest: string[];
}

const VERSION = /^\d+\.\d+\.\d+(?:-[0-9A-Za-z.-]+)?$/u;

/** Why `core` is not a value `--core` takes, or undefined when it is: core's `next`, or a version npm publishes. */
function coreProblem(core: string | undefined): string | undefined {
  if (core === undefined || core.startsWith("--")) return "--core needs a value: a published core version, or next";
  if (core === "next" || VERSION.test(core)) return undefined;
  if (/[/\\]|\.tgz$|^file:/u.test(core)) {
    return `--core takes a published version, not ${core}: a local tarball has no registry signatures, so the managed install refuses it. Publish it to next (or as a -next.N preview) and name that version`;
  }
  return `--core takes a published core version or next, not ${core}`;
}

/** The `--core` option at `argv[index]` (`--core <value>` or `--core=<value>`): its value, and the index it ends at. */
function readCore(argv: readonly string[], index: number): { core: string; last: number } {
  const separate = argv[index] === "--core";
  const core = separate ? argv[index + 1] : (argv[index] as string).slice("--core=".length);
  const problem = coreProblem(core);
  if (problem !== undefined) throw new Error(problem);
  return { core: core as string, last: separate ? index + 1 : index };
}

/** Reads `--core` and `--agent` out of `argv` and leaves the rest for vitest; throws on a `--core` it cannot take. */
export function journeyRun(argv: readonly string[]): JourneyRun {
  const env: Record<string, string> = {};
  const vitest: string[] = [];
  for (let index = 0; index < argv.length; index++) {
    const argument = argv[index] as string;
    if (argument === "--agent") {
      env.RERAIL_JOURNEY_AGENT = "1";
    } else if (argument === "--core" || argument.startsWith("--core=")) {
      const { core, last } = readCore(argv, index);
      env.RERAIL_JOURNEY_CORE = core;
      index = last;
    } else {
      vitest.push(argument);
    }
  }
  return { env, vitest };
}

if (process.argv[1] !== undefined && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  let run: JourneyRun;
  try {
    run = journeyRun(process.argv.slice(2));
  } catch (error) {
    console.error(error instanceof Error ? error.message : String(error));
    process.exit(2);
  }
  const vitest = join(dirname(createRequire(import.meta.url).resolve("vitest/package.json")), "vitest.mjs");
  const config = join(dirname(fileURLToPath(import.meta.url)), "..", "vitest.journeys.config.ts");
  const result = spawnSync(process.execPath, [vitest, "run", "--config", config, ...run.vitest], { stdio: "inherit", env: { ...process.env, ...run.env } });
  if (result.error !== undefined) throw result.error;
  process.exit(result.status ?? 1);
}
