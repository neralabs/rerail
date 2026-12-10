import { execFileSync } from "node:child_process";

export class NodeVersion {
  static #warned = false;

  static of(node: string): string | undefined {
    try {
      return execFileSync(node, ["--version"], { encoding: "utf8" }).trim();
    } catch (error) {
      if (!NodeVersion.#warned) {
        NodeVersion.#warned = true;
        process.stderr.write(`rerail: cannot run ${node} --version: ${(error as Error).message}\n`);
      }
      return undefined;
    }
  }
}
