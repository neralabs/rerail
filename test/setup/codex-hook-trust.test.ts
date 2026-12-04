import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { mkdtemp } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { codexHookTrust, codexHookTrustLine } from "../../src/setup/codex-hook-trust.js";
import { registerHarnesses } from "../../src/setup/harness-registration.js";
import { removeFolder } from "../support/platform/remove-folder.js";

const folders: string[] = [];
afterEach(async () => {
  await Promise.all(folders.splice(0).map(path => removeFolder(path)));
});

/** Codex's state key label and the group and handler index Rerail's hook sits at when hooks.json held nothing else. */
const OWN_HOOKS = ["session_start", "user_prompt_submit", "pre_tool_use", "post_tool_use", "stop"].map(label => ({ label, group: 0 }));

/** A Codex home under a temporary home with Rerail's hooks registered there by set-up's own registration. */
async function codexHome(platform: NodeJS.Platform = process.platform): Promise<{ home: string; hooksFile: string }> {
  const base = await mkdtemp(join(tmpdir(), "rerail-codex-trust-"));
  folders.push(base);
  const root = join(base, "rerail");
  mkdirSync(join(root, "dist"), { recursive: true });
  writeFileSync(join(root, "package.json"), JSON.stringify({ name: "@neralabs/rerail", version: "1.0.0" }));
  const home = join(base, "home");
  mkdirSync(join(home, ".codex"), { recursive: true });
  await registerHarnesses({ root, home, nodePath: process.execPath, harnesses: ["codex"], platform });
  return { home, hooksFile: join(home, ".codex", "hooks.json") };
}

/** A `[hooks.state.…]` table as Codex writes it, with its key a TOML literal string. */
function stateTable(hooksFile: string, label: string, group: number, body: string): string {
  return `[hooks.state.'${hooksFile}:${label}:${group}:0']\n${body}\n`;
}

const trusted = 'trusted_hash = "sha256:b87d0000"';

describe("Codex hook trust", () => {
  it("says Codex runs none of Rerail's hooks when Codex has no config.toml", async () => {
    const { home } = await codexHome();
    expect(codexHookTrustLine(home)).toBe(
      "Codex runs none of Rerail's hooks until you trust them, so Rerail records nothing of Codex sessions. Open Codex and run /hooks to trust them.",
    );
  });

  it("says nothing once every hook is trusted, among the other settings Codex keeps", async () => {
    const { home, hooksFile } = await codexHome();
    const tables = OWN_HOOKS.map(({ label, group }) => stateTable(hooksFile, label, group, trusted)).join("\n");
    writeFileSync(join(home, ".codex", "config.toml"), `model = "gpt-5"\n\n[projects."/Users/me/code"]\ntrust_level = "trusted"\n\n${tables}`);
    expect(codexHookTrustLine(home)).toBeUndefined();
  });

  it("names the one hook with no trust recorded", async () => {
    const { home, hooksFile } = await codexHome();
    const tables = OWN_HOOKS.filter(({ label }) => label !== "session_start").map(({ label, group }) => stateTable(hooksFile, label, group, trusted));
    writeFileSync(join(home, ".codex", "config.toml"), tables.join("\n"));
    expect(codexHookTrustLine(home)).toBe(
      "Codex does not run Rerail's SessionStart hook until you trust it, so Rerail records Codex sessions only in part. Open Codex and run /hooks to trust it.",
    );
  });

  it("says a hook turned off in /hooks is off, though it is trusted", async () => {
    const { home, hooksFile } = await codexHome();
    const tables = OWN_HOOKS.map(({ label, group }) => stateTable(hooksFile, label, group, label === "stop" ? `${trusted}\nenabled = false` : trusted));
    writeFileSync(join(home, ".codex", "config.toml"), tables.join("\n"));
    expect(codexHookTrustLine(home)).toBe(
      "Rerail's Stop hook is turned off in Codex, so Rerail records Codex sessions only in part. Open Codex and run /hooks to turn it on.",
    );
  });

  it("reads trust at the index Rerail's hook has, not the person's own hook before it", async () => {
    const { home, hooksFile } = await codexHome();
    const hooks = JSON.parse(readFileSync(hooksFile, "utf8")) as { hooks: Record<string, unknown[]> };
    hooks.hooks.SessionStart!.unshift({ hooks: [{ type: "command", command: "python3 /Users/me/own-hook.py" }] });
    writeFileSync(hooksFile, JSON.stringify(hooks));
    // Trust recorded for the person's hook at group 0 and for each other Rerail hook; Rerail's SessionStart is group 1.
    const tables = OWN_HOOKS.map(({ label, group }) => stateTable(hooksFile, label, group, trusted));
    writeFileSync(join(home, ".codex", "config.toml"), tables.join("\n"));
    expect(codexHookTrustLine(home)).toContain("Codex does not run Rerail's SessionStart hook until you trust it");
    writeFileSync(join(home, ".codex", "config.toml"), [...tables, stateTable(hooksFile, "session_start", 1, trusted)].join("\n"));
    expect(codexHookTrustLine(home)).toBeUndefined();
  });

  it("says nothing when config.toml is not TOML it can read, or hooks.json holds none of Rerail's hooks", async () => {
    const { home, hooksFile } = await codexHome();
    writeFileSync(join(home, ".codex", "config.toml"), `[hooks.state.'${hooksFile}:stop:0:0'\ntrusted_hash = "x"\n`);
    expect(codexHookTrustLine(home)).toBeUndefined();
    writeFileSync(hooksFile, JSON.stringify({ hooks: { Stop: [{ hooks: [{ type: "command", command: "python3 /Users/me/own-hook.py" }] }] } }));
    expect(codexHookTrustLine(home)).toBeUndefined();
  });

  describe("on Windows", () => {
    // Codex names hooks.json by the Windows profile path; the hooks are those set-up writes for Windows (PowerShell).
    const named = String.raw`C:\Users\me\.codex\hooks.json`;
    const trust = (hooksText: string, config: string) => codexHookTrust([named], hooksText, config, "win32");

    it("matches a single-quoted key with backslashes, in any letter case", async () => {
      const { hooksFile } = await codexHome("win32");
      const hooksText = readFileSync(hooksFile, "utf8");
      const config = OWN_HOOKS.map(({ label, group }) => stateTable(String.raw`c:\users\ME\.codex\hooks.json`, label, group, trusted)).join("\n");
      expect(trust(hooksText, config)).toMatchObject({ untrusted: [], off: [] });
    });

    it("matches a double-quoted key whose backslashes are escaped", async () => {
      const { hooksFile } = await codexHome("win32");
      const hooksText = readFileSync(hooksFile, "utf8");
      const config = OWN_HOOKS.map(({ label, group }) => `[hooks.state.${JSON.stringify(`${named}:${label}:${group}:0`)}]\n${trusted}\n`).join("\n");
      expect(trust(hooksText, config)).toMatchObject({ untrusted: [], off: [] });
    });

    it("does not count trust recorded for another hooks.json", async () => {
      const { hooksFile } = await codexHome("win32");
      const hooksText = readFileSync(hooksFile, "utf8");
      const config = OWN_HOOKS.map(({ label, group }) => stateTable(String.raw`C:\Users\other\.codex\hooks.json`, label, group, trusted)).join("\n");
      expect(trust(hooksText, config)?.untrusted).toEqual(["SessionStart", "UserPromptSubmit", "PreToolUse", "PostToolUse", "Stop"]);
    });
  });
});
