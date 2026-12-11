import { spawn } from "node:child_process";
import { once } from "node:events";
import { join } from "node:path";
import { pathToFileURL } from "node:url";

const launcher = pathToFileURL(join(process.cwd(), "dist/runtime/daemon-control.js"));
const { machineWithoutEngine, relaunchDaemon } = await import(launcher.href);
const [, , log, ...args] = process.argv;
let child;
relaunchDaemon(args, log, {
  ...machineWithoutEngine(),
  spawn(...args) {
    child = spawn(...args);
    return child;
  },
});
child.ref();
try {
  const [code, signal] = await once(child, "exit", { signal: AbortSignal.timeout(25_000) });
  console.log(JSON.stringify({ code, signal }));
} finally {
  if (child.exitCode === null && child.signalCode === null) child.kill("SIGKILL");
}
