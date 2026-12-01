import { describe, expect, it } from "vitest";
import { launcherInvocations } from "./support/command-files.js";

describe("the launcher commands of an installed slash-command file", () => {
  it("reads the arguments of each command line in a fenced block, with quoted words as one", () => {
    const file = [
      "---",
      "allowed-tools: Bash(/usr/bin/node /home/me/cli.js stop *)",
      "---",
      "Run exactly this:",
      "",
      "```sh",
      "'/opt/my node/bin/node' /home/me/rerail/current/dist/cli/cli.js stop claude-code '${CLAUDE_SESSION_ID}'",
      "```",
      "Or: `/usr/bin/node /home/me/cli.js manage` (not fenced).",
      "```powershell",
      "& 'C:\\node\\node.exe' 'C:\\rerail\\dist\\cli\\cli.js' show-me --json",
      "```",
    ].join("\n");
    expect(launcherInvocations(file)).toEqual([
      ["stop", "claude-code", "${CLAUDE_SESSION_ID}"],
      ["show-me", "--json"],
    ]);
  });
});
