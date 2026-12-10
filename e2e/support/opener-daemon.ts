/**
 * The dashboard's daemon for a browser spec that needs the link the daemon hands its own opener (a link no caller sees,
 * which remembers the browser that opens it): run as `rerail daemon` runs it (`runHomeDaemon`), but its opener appends
 * each link to the file `RERAIL_E2E_OPENED` names and opens nothing, so the spec opens it in its own browser.
 * `scenario-daemon.ts` starts it; nothing outside the browser specs reads that variable.
 */
import { appendFileSync } from "node:fs";
import { runHomeDaemon } from "../../src/daemon/daemon.js";
import { startGitWithoutCopying } from "../../src/engine/git-start.js";
import { startGitInThread } from "../../src/engine/git-starter/git-thread.js";
import { loadNativeBinding } from "../../src/engine/native/native.js";

const opened = process.env.RERAIL_E2E_OPENED;
if (opened === undefined || opened === "") throw new Error("RERAIL_E2E_OPENED names no file for the links the daemon opens");

startGitWithoutCopying(loadNativeBinding);
startGitInThread();
await runHomeDaemon(process.argv.slice(2), {
  openPage: async (link) => {
    appendFileSync(opened, `${link}\n`);
    return { opening: "system-browser" };
  },
});
