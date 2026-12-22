/**
 * Bundled ahead of the daemon's entry by test/engine/git-start.test.ts: the bundled daemon holds its own copy of the Git
 * module, so the functions published here are the ones its entry configures. The test's preload subscribes before the
 * bundle runs.
 */
import { channel } from "node:diagnostics_channel";
import { gitExecutable, gitHead, runGit } from "../../../src/engine/git.js";
import { gitAsksEnded } from "../../../src/engine/native/git-access.js";

channel("rerail:daemon:git").publish({ gitExecutable, gitHead, runGit, gitAsksEnded });
