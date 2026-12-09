/**
 * `npm run journeys -- [--core <published version | next> | --build <folder>] [--agent] [<vitest arguments>]`: runs the
 * release journeys (vitest.journeys.config.ts) on the candidate set of a core version npm has published. `--core` sets
 * `RERAIL_JOURNEY_CORE` (core's `next` when neither is given); `--agent` sets `RERAIL_JOURNEY_AGENT=1`, which runs the
 * agent tier too. Everything else goes to vitest as it is.
 *
 * `--build <folder>` runs them on a build no registry has: the folder package.yml uploads as `rerail-package` (core's
 * tarball and its engine packages'). The folder is indexed once, each version signed with a key made for the run
 * (support/registry/local-build.ts), and every sandbox's registry serves it as if it were published to `next`. The candidate
 * set is the build's core with the packs npm has for it. `--core` beside it must name the build's version. A run on a
 * build is how main is tested before a release (journeys-nightly.yml); it never records a pass.
 *
 * A tarball given to `--core` is refused: handed to npm as a file it has no registry signatures, so the managed
 * install's `npm audit signatures` step would refuse it, and getting past that would test another install path than
 * the one people take.
 */
import { spawnSync } from "node:child_process";
import { mkdtempSync, rmSync } from "node:fs";
import { createRequire } from "node:module";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { indexBuild, writeBuild } from "./support/registry/local-build.js";

/** What one run needs: the variables `--core` and `--agent` set, the folder `--build` names, and the arguments vitest gets. */
export interface JourneyRun {
  env: Record<string, string>;
  vitest: string[];
  build?: string;
}

const VERSION = /^\d+\.\d+\.\d+(?:-[0-9A-Za-z.-]+)?$/u;

/** Why `core` is not a value `--core` takes, or undefined when it is: core's `next`, or a version npm publishes. */
function coreProblem(core: string | undefined): string | undefined {
  if (core === undefined || core.startsWith("--")) return "--core needs a value: a published core version, or next";
  if (core === "next" || VERSION.test(core)) return undefined;
  if (/[/\\]|\.tgz$|^file:/u.test(core)) {
    return `--core takes a published version, not ${core}: a local tarball has no registry signatures, so the managed install refuses it. Publish it to next (or as a -next.N preview) and name that version, or give the folder of a build's tarballs to --build`;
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

/** The `--build` option at `argv[index]` (`--build <folder>` or `--build=<folder>`): its folder, and the index it ends at. */
function readBuildFolder(argv: readonly string[], index: number): { folder: string; last: number } {
  const separate = argv[index] === "--build";
  const folder = separate ? argv[index + 1] : (argv[index] as string).slice("--build=".length);
  if (folder === undefined || folder === "" || folder.startsWith("--")) throw new Error("--build needs a value: the folder of a build's tarballs (package.yml's rerail-package)");
  return { folder, last: separate ? index + 1 : index };
}

const names = (argument: string, option: string): boolean => argument === option || argument.startsWith(`${option}=`);

/**
 * Reads `--core`, `--build` and `--agent` out of `argv` and leaves the rest for vitest; throws on a `--core` or a
 * `--build` it cannot take.
 */
export function journeyRun(argv: readonly string[]): JourneyRun {
  const run: JourneyRun = { env: {}, vitest: [] };
  for (let index = 0; index < argv.length; index++) {
    const argument = argv[index] as string;
    if (argument === "--agent") {
      run.env.RERAIL_JOURNEY_AGENT = "1";
    } else if (names(argument, "--core")) {
      const { core, last } = readCore(argv, index);
      run.env.RERAIL_JOURNEY_CORE = core;
      index = last;
    } else if (names(argument, "--build")) {
      const { folder, last } = readBuildFolder(argv, index);
      run.build = folder;
      index = last;
    } else {
      run.vitest.push(argument);
    }
  }
  return run;
}

/**
 * The variables of a run on the build in `folder`, whose index is written into `scratch`: where the index is, and the
 * build's core version as the core under test. Throws when `core`, the version `--core` named, is another one.
 */
export function buildEnvironment(folder: string, scratch: string, core: string | undefined): Record<string, string> {
  const build = indexBuild(folder);
  if (core !== undefined && core !== build.core) throw new Error(`--core names ${core}, and the build in ${folder} is ${build.core}: leave --core out, or name the build's version`);
  const index = join(scratch, "build.json");
  writeBuild(build, index);
  return { RERAIL_JOURNEY_BUILD: index, RERAIL_JOURNEY_CORE: build.core };
}

/** Runs vitest on the journeys with `env` added to the environment, and answers its exit code. */
function runVitest(args: readonly string[], env: Record<string, string>): number {
  const vitest = join(dirname(createRequire(import.meta.url).resolve("vitest/package.json")), "vitest.mjs");
  const config = join(dirname(fileURLToPath(import.meta.url)), "..", "vitest.journeys.config.ts");
  const result = spawnSync(process.execPath, [vitest, "run", "--config", config, ...args], { stdio: "inherit", env: { ...process.env, ...env } });
  if (result.error !== undefined) throw result.error;
  return result.status ?? 1;
}

/** Runs the journeys as `run` says; a build is indexed into a scratch folder that is removed once vitest ends. */
function runJourneys(run: JourneyRun): number {
  if (run.build === undefined) return runVitest(run.vitest, run.env);
  const scratch = mkdtempSync(join(tmpdir(), "rerail-journeys-build-"));
  try {
    return runVitest(run.vitest, { ...run.env, ...buildEnvironment(run.build, scratch, run.env.RERAIL_JOURNEY_CORE) });
  } finally {
    rmSync(scratch, { recursive: true, force: true });
  }
}

if (process.argv[1] !== undefined && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  let status: number;
  try {
    status = runJourneys(journeyRun(process.argv.slice(2)));
  } catch (error) {
    console.error(error instanceof Error ? error.message : String(error));
    process.exit(2);
  }
  process.exit(status);
}
