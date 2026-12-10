// Started by the daemon-stop tests as `node slow-exit.mjs <code>`: stands for a hook that is still finishing its work
// when it is asked to stop, so it ignores SIGTERM, takes a second and a half, and then exits with <code>.
import { setTimeout as delay } from "node:timers/promises";

const [code] = process.argv.slice(2);
process.on("SIGTERM", () => {
  process.stdout.write("stopping\n");
});
process.stdout.write("started\n");
await delay(1_500);
process.exitCode = Number(code ?? 0);
