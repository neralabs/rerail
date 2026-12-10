import { spawn } from "node:child_process";

/**
 * Runs `command` with `args` and answers its exit code, or null when it could not start or ran past `timeoutMs`.
 * The child's error, exit and the timer can each end the run; only the first one counts.
 */
export function runChild(
  command: string, args: readonly string[], timeoutMs: number, log: (line: string) => void,
): Promise<number | null> {
  return new Promise(resolve => {
    const child = spawn(command, args, { stdio: "ignore" });
    let settled = false;
    const finish = (code: number | null, why: string): void => {
      if (settled) return;
      settled = true;
      clearTimeout(timer);
      log(`rerail: ${command} ${why}\n`);
      resolve(code);
    };
    const timer = setTimeout(() => {
      child.kill();
      finish(null, `did not finish in ${timeoutMs} ms`);
    }, timeoutMs);
    timer.unref();
    child.on("error", error => finish(null, `could not start: ${error.message}`));
    child.on("exit", code => finish(code, `exited with ${code}`));
  });
}
