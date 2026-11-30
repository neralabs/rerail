/**
 * Runs a program a journey step needs (npx, a coding agent's hook command) and collects what it prints. Always
 * asynchronous: the candidate registry answers npm from this same process, so a synchronous spawn would leave npm
 * waiting on a registry that cannot answer until the spawn returns.
 */
import { spawn } from "node:child_process";

export interface ProgramResult {
  stdout: string;
  stderr: string;
  status: number;
}

export function runProgram(
  file: string,
  args: readonly string[],
  options: { cwd: string; env: NodeJS.ProcessEnv; input?: string; timeoutMs: number; shell?: boolean },
): Promise<ProgramResult> {
  return new Promise((resolve, reject) => {
    const child = spawn(file, [...args], { cwd: options.cwd, env: options.env, shell: options.shell ?? false, stdio: ["pipe", "pipe", "pipe"] });
    const stdout: Buffer[] = [];
    const stderr: Buffer[] = [];
    const timer = setTimeout(() => {
      child.kill();
      reject(new Error(`${file} ${args.join(" ")} did not finish in ${options.timeoutMs / 1000} s; it printed:\n${Buffer.concat(stderr).toString("utf8")}`));
    }, options.timeoutMs);
    child.stdout.on("data", (chunk: Buffer) => stdout.push(chunk));
    child.stderr.on("data", (chunk: Buffer) => stderr.push(chunk));
    child.on("error", (error) => {
      clearTimeout(timer);
      reject(error);
    });
    child.on("close", (status) => {
      clearTimeout(timer);
      resolve({ stdout: Buffer.concat(stdout).toString("utf8"), stderr: Buffer.concat(stderr).toString("utf8"), status: status ?? 1 });
    });
    child.stdin.on("error", () => undefined);
    child.stdin.end(options.input ?? "");
  });
}
