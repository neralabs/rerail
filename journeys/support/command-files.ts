/**
 * The commands a host's installed slash-command file tells its coding agent to run. Each file (Claude Code's and
 * Cursor's `commands/<name>.md`, Codex's `skills/<name>/SKILL.md`) holds the launcher's command lines in fenced blocks.
 */
import { readFileSync } from "node:fs";
import { join } from "node:path";
import type { Host } from "./scripted-agent.js";

/** Where set-up put the file for `/<name>` (`$<name>` in Codex), under the sandbox's home. */
export function commandFile(home: string, host: Host, name: string): string {
  switch (host) {
    case "claude-code": return join(home, ".claude", "commands", `${name}.md`);
    case "cursor": return join(home, ".cursor", "commands", `${name}.md`);
    case "codex": return join(home, ".codex", "skills", name, "SKILL.md");
  }
}

/** The words of a command line: a quoted run is one word, without its quotes. */
function words(line: string): string[] {
  return [...line.matchAll(/'([^']*)'|"([^"]*)"|(\S+)/gu)].map((match) => match[1] ?? match[2] ?? match[3] ?? "");
}

/**
 * The arguments of every launcher command line in the fenced blocks of `markdown`: a line `<node> <…/cli.js> <args>`
 * (a PowerShell line starts with `&`). A coding agent's own placeholder, such as `${CLAUDE_SESSION_ID}`, is left as written.
 */
export function launcherInvocations(markdown: string): string[][] {
  const invocations: string[][] = [];
  let fenced = false;
  for (const line of markdown.split("\n")) {
    if (line.trim().startsWith("```")) {
      fenced = !fenced;
      continue;
    }
    if (!fenced) continue;
    const parts = words(line.trim()).filter((word) => word !== "&");
    const launcher = parts.findIndex((word) => /cli\.js$/u.test(word));
    if (launcher !== -1) invocations.push(parts.slice(launcher + 1));
  }
  return invocations;
}

/** The launcher commands of the file for `/<name>` on `host`, a session's placeholder replaced by `sessionId`. */
export function installedInvocations(home: string, host: Host, name: string, sessionId: string): string[][] {
  const text = readFileSync(commandFile(home, host, name), "utf8");
  return launcherInvocations(text).map((args) => args.map((word) => (word === "${CLAUDE_SESSION_ID}" ? sessionId : word)));
}
