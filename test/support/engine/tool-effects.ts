import type { CallEffect } from "../../../src/engine/index.js";
import { namedPaths } from "../../../src/harness/index.js";

/**
 * What an adapter would say a call does (`CallEffect`), for tests that drive the core with a tool's name and input as
 * a coding agent's hook sends them: an edit tool's files as its input names them (relative ones from the session's
 * folder), a shell tool's command, anything else may write anything. Each adapter's own table is tested with it
 * (`test/hosts/harness-provenance.test.ts`); this is the core tests' one stand-in for all of them.
 */
export function effectOf(toolName: string, input: unknown): CallEffect {
  if (/^(?:write|edit|multiedit|ast_edit|apply_patch|notebookedit)$/iu.test(toolName)) {
    const files = namedPaths(input);
    return files.length > 0 ? { kind: "edit", files } : { kind: "other" };
  }
  if (/bash|shell|exec|terminal|command|cmd/iu.test(toolName)) {
    const command = input !== null && typeof input === "object" && "command" in input && typeof input.command === "string" ? input.command : "";
    const background = input !== null && typeof input === "object" && "run_in_background" in input && input.run_in_background === true;
    return { kind: "command", command, shell: "posix", background };
  }
  if (/^(?:read|grep|glob|ls|find)$/iu.test(toolName)) return { kind: "read" };
  return { kind: "other" };
}
