// Release prep's task file, .github/release-prep.md (docs/release.md, "Release pull request"): the ```json
// reviewer-task block neralabs/reviewer's task workflow reads from main, which says which paths and package.json keys
// a run may change. The applier and the plan step read the same rules from it here, so a path the push job would
// refuse is refused while the model works. Reviewer checks the whole block; this reads only what release prep's own
// scripts use.
import { readFileSync } from "node:fs";
import { posix } from "node:path";

const BLOCK = /^```json reviewer-task[ \t]*\n([\s\S]*?)^```/gmu;

/** The JSON value of the task file's one block, its `text`. */
function blockValue(text) {
  try {
    return JSON.parse(text);
  } catch (error) {
    throw new Error(`the task file's block is not JSON: ${error.message}`);
  }
}

const isObject = (value) => value !== null && typeof value === "object" && !Array.isArray(value);

/** The task file's block, parsed, from its Markdown: exactly one ```json reviewer-task block holding a JSON object. */
export function readTaskFile(markdown) {
  const blocks = [...markdown.matchAll(BLOCK)];
  if (blocks.length !== 1) throw new Error(`the task file needs exactly one \`\`\`json reviewer-task block, found ${blocks.length}`);
  const task = blockValue(blocks[0][1]);
  if (!isObject(task) || !Array.isArray(task.editablePaths) || !isObject(task.packageJsonKeys)) throw new Error("the task file's block needs editablePaths and packageJsonKeys");
  return task;
}

/** Release prep's task file, read from this checkout: the trusted copy's own when a script runs from it. */
export const releasePrepTask = () => readTaskFile(readFileSync(new URL("../../../.github/release-prep.md", import.meta.url), "utf8"));

/**
 * Whether `path` matches at least one of `patterns` without `!` and none with it, by `path.posix.matchesGlob`, as
 * Reviewer's push job matches the task file's editablePaths. Order does not matter.
 */
export function editablePath(path, patterns) {
  const negated = patterns.filter((pattern) => pattern.startsWith("!")).map((pattern) => pattern.slice(1));
  const allowed = patterns.filter((pattern) => !pattern.startsWith("!"));
  return allowed.some((pattern) => posix.matchesGlob(path, pattern)) && !negated.some((pattern) => posix.matchesGlob(path, pattern));
}
