import { readFileSync } from "node:fs";

export function readme(dir) {
  /**
   * Reads the package README for the release notes.
   *
   * TODO docs for the new pack commands once they ship
   */
  return readFileSync(`${dir}/README.md`, "utf8");
}
