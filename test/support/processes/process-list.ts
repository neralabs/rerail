/** The machine sets the size of a process list. Even a few long commands can exceed Node's 1 MiB default. */
import { execFile, execFileSync, type ExecFileSyncOptionsWithStringEncoding } from "node:child_process";
import { promisify } from "node:util";

const options = { encoding: "utf8", windowsHide: true, maxBuffer: Infinity } satisfies ExecFileSyncOptionsWithStringEncoding;

export function readProcessListSync(file: string, args: readonly string[]): string {
  return execFileSync(file, args, options);
}

export async function readProcessList(file: string, args: readonly string[]): Promise<string> {
  const { stdout } = await promisify(execFile)(file, args, options);
  return stdout;
}
