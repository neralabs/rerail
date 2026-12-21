import { execFileSync } from "node:child_process";
import { mkdtempSync, readFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterAll, describe, expect, it, vi } from "vitest";
import { commandUsage, usage, usageLines } from "../../src/cli/index.js";
import { runActivateCommand, runActivationRequestCommand, runProfileCommand } from "../../src/cli/activation-cli.js";
import { runAuditCommand } from "../../src/cli/audit-cli.js";
import { runConfigCommand } from "../../src/cli/config/config-cli.js";
import { runEngineCommand } from "../../src/cli/engine-cli.js";
import { runFeedbackCommand } from "../../src/cli/feedback-cli.js";
import { runMergeAssistCommand } from "../../src/cli/merge-assist-cli.js";
import { runMigrateCommand } from "../../src/cli/migration/migrate-cli.js";
import { runRuleMigrationCommand } from "../../src/cli/migration/rule-migration-cli.js";
import { runPacksCalibrateCommand } from "../../src/cli/packs-calibrate.js";
import { runPacksCommand } from "../../src/cli/packs-cli.js";
import { runResetCommand, runRulesCommand } from "../../src/cli/project-cli.js";
import { runProvenanceCommand } from "../../src/cli/provenance/provenance-cli.js";
import { runRemoteCommand } from "../../src/cli/remote-cli.js";
import { runRuleEvidenceCommand } from "../../src/cli/rule-evidence.js";
import { runScrubCommand } from "../../src/cli/scrub-cli.js";
import { runInstallCommand, runSetupCommand } from "../../src/cli/setup-cli.js";
import { runShowMeCommand } from "../../src/cli/show-me.js";
import { runSupportBundleCommand } from "../../src/cli/support-bundle.js";
import { PACKAGE_ROOT } from "../../src/engine/index.js";
import { removeFolderSync } from "../support/platform/remove-folder.js";

describe("rerail help", () => {
  const home = mkdtempSync(join(tmpdir(), "rerail-usage-"));
  afterAll(() => removeFolderSync(home));

  it("names the running version as the release that leaves out features in internal testing", () => {
    const { version } = JSON.parse(readFileSync(join(PACKAGE_ROOT, "package.json"), "utf8")) as { version: string };
    const usageText = execFileSync(process.execPath, ["--import", "tsx", join(PACKAGE_ROOT, "src/cli/cli.ts"), "--rerail-managed-child", "help"], {
      cwd: PACKAGE_ROOT,
      encoding: "utf8",
      env: { ...process.env, RERAIL_HOME: home },
    });
    expect(usageText).toContain(`[Internal testing] Not part of the ${version} release:`);
  }, 60_000);
});

describe("usageLines", () => {
  it("lists each usage line once, starting with rerail", () => {
    const lines = usageLines();
    expect(lines).toContain("rerail status");
    expect(lines).toContain("rerail daemon stop");
    expect(lines).toContain("rerail rules move [--repo <dir>] [--rule <id>] [--remove-local [--force]] [--all] [--no-prompt]");
    expect(lines.every(line => line.startsWith("rerail "))).toBe(true);
    expect(new Set(lines).size).toBe(lines.length);
  });
});

describe("commandUsage", () => {
  it.each([
    ["rules", undefined, ["rerail rules export ", "rerail rules import ", "rerail rules show ", "rerail rules test ", "rerail rules add ", "rerail rules evidence ", "rerail rules move ", "rerail rules migrate "]],
    ["rules", "export", ["rerail rules export "]],
    ["rules", "import", ["rerail rules import "]],
    ["rules", "evidence", ["rerail rules evidence "]],
    ["rules", "move", ["rerail rules move "]],
    ["rules", "migrate", ["rerail rules migrate "]],
    ["migrate", undefined, ["rerail migrate "]],
    ["packs", undefined, ["rerail packs [list]", "rerail packs add ", "rerail packs remove ", "rerail packs update", "rerail packs recommend ", "rerail packs calibrate "]],
    ["packs", "list", ["rerail packs [list]"]],
    ["packs", "calibrate", ["rerail packs calibrate "]],
    ["remote", "list", ["rerail remote list|status "]],
    ["remote", "status", ["rerail remote list|status "]],
    ["remote", "include", ["rerail remote exclude|include "]],
    ["merge-assist", "dismiss", ["rerail merge-assist [status|on|off|scan|conflicts|dismiss "]],
    ["merge-assist", "settings", ["rerail merge-assist settings "]],
    ["activate", undefined, ["rerail [--profile <name>] activate --file ", "rerail [--profile <name>] activate --code "]],
    ["activation", "request", ["rerail [--profile <name>] activation request "]],
    ["profile", "select", ["rerail [--profile <name>] profile [status|select|remove]"]],
  ] as const)("selects the matching usage lines for %s (%s)", (command, subcommand, prefixes) => {
    const text = commandUsage(command, subcommand);
    const lines = text.split("\n");
    expect(lines[0]).toBe("Usage:");
    expect(lines.slice(1)).toHaveLength(prefixes.length);
    for (const prefix of prefixes) expect(lines.some(line => line.startsWith(`  ${prefix}`))).toBe(true);
  });

  it("does not mix prefix-sharing commands and falls back to full usage when unknown", () => {
    expect(commandUsage("start")).not.toContain("rerail state");
    expect(commandUsage("start")).not.toContain("rerail status");
    expect(commandUsage("activate")).not.toContain("activation request");
    expect(commandUsage("update")).not.toContain("--profile");
    expect(commandUsage("no-such-command")).toBe(usage());
  });
});

describe("command runners handle --help and -h", () => {
  const captureStdout = async (run: () => number | Promise<number>): Promise<{ exit: number; stdout: string }> => {
    let stdout = "";
    const spy = vi.spyOn(process.stdout, "write").mockImplementation(chunk => {
      stdout += String(chunk);
      return true;
    });
    try {
      return { exit: await run(), stdout };
    } finally {
      spy.mockRestore();
    }
  };

  const unused = {} as never;
  const cases: ReadonlyArray<readonly [string, string, string | undefined, (flag: string) => number | Promise<number>]> = [
    ["rules", "rules", undefined, flag => runRulesCommand([flag], usage)],
    ["rules export", "rules", "export", flag => runRulesCommand(["export", flag], usage)],
    ["rules import", "rules", "import", flag => runRulesCommand(["import", flag], usage)],
    ["rules evidence", "rules", "evidence", flag => runRuleEvidenceCommand([flag], usage)],
    ["rules move", "rules", "move", flag => runRuleMigrationCommand([flag], usage)],
    ["packs", "packs", undefined, flag => runPacksCommand([flag], usage, unused)],
    ["packs list", "packs", "list", flag => runPacksCommand(["list", flag], usage, unused)],
    ["packs add", "packs", "add", flag => runPacksCommand(["add", flag], usage, unused)],
    ["packs remove", "packs", "remove", flag => runPacksCommand(["remove", flag], usage, unused)],
    ["packs update", "packs", "update", flag => runPacksCommand(["update", flag], usage, unused)],
    ["packs recommend", "packs", "recommend", flag => runPacksCommand(["recommend", flag], usage, unused)],
    ["packs calibrate", "packs", "calibrate", flag => runPacksCalibrateCommand([flag], usage)],
    ["config", "config", undefined, flag => runConfigCommand([flag], usage)],
    ["config check", "config", "check", flag => runConfigCommand(["check", flag], usage)],
    ["config resolve", "config", "resolve", flag => runConfigCommand(["resolve", flag], usage)],
    ["config install", "config", "install", flag => runConfigCommand(["install", flag], usage)],
    ["config migrate", "config", "migrate", flag => runConfigCommand(["migrate", flag], usage)],
    ["migrate", "migrate", undefined, flag => runMigrateCommand([flag], { cwd: "/unused", out: process.stdout, env: {} })],
    ["feedback", "feedback", undefined, flag => runFeedbackCommand([flag], usage, { packageVersion: "0.0.0" })],
    ["feedback list", "feedback", "list", flag => runFeedbackCommand(["list", flag], usage, { packageVersion: "0.0.0" })],
    ["support-bundle", "support-bundle", undefined, flag => runSupportBundleCommand([flag], usage, { packageVersion: "0.0.0" })],
    ["show-me", "show-me", undefined, flag => runShowMeCommand([flag], usage)],
    ["reset", "reset", undefined, flag => runResetCommand([flag], usage)],
    ["scrub", "scrub", undefined, flag => runScrubCommand([flag], usage)],
    ["settings", "settings", undefined, flag => runAuditCommand("settings", [flag], { home: "/unused" })],
    ["scan", "scan", undefined, flag => runAuditCommand("scan", [flag], { home: "/unused" })],
    ["provenance", "provenance", undefined, flag => runProvenanceCommand([flag], { home: "/unused" })],
    ["provenance claim", "provenance", "claim", flag => runProvenanceCommand(["claim", flag], { home: "/unused" })],
    ["provenance dispatch", "provenance", "dispatch", flag => runProvenanceCommand(["dispatch", flag], { home: "/unused" })],
    ["remote", "remote", undefined, flag => runRemoteCommand([flag], { home: "/unused" })],
    ["remote add", "remote", "add", flag => runRemoteCommand(["add", flag], { home: "/unused" })],
    ["remote list", "remote", "list", flag => runRemoteCommand(["list", flag], { home: "/unused" })],
    ["engine", "engine", undefined, flag => runEngineCommand([flag], usage)],
    ["engine dump", "engine", "dump", flag => runEngineCommand(["dump", flag], usage)],
    ["merge-assist", "merge-assist", undefined, flag => runMergeAssistCommand([flag], usage)],
    ["merge-assist settings", "merge-assist", "settings", flag => runMergeAssistCommand(["settings", flag], usage)],
    ["setup", "setup", undefined, flag => runSetupCommand([flag], unused)],
    ["install", "install", undefined, flag => runInstallCommand([flag], unused)],
    ["activate", "activate", undefined, flag => runActivateCommand([flag], unused, "0.0.0")],
    ["activation", "activation", undefined, flag => runActivationRequestCommand([flag], unused, "0.0.0")],
    ["activation request", "activation", "request", flag => runActivationRequestCommand(["request", flag], unused, "0.0.0")],
    ["profile", "profile", undefined, flag => runProfileCommand([flag], unused, unused)],
    ["profile select", "profile", "select", flag => runProfileCommand(["select", flag], unused, unused)],
  ];

  it.each(cases)("%s prints its usage and exits 0 for --help and -h", async (_label, command, subcommand, run) => {
    const expected = `${commandUsage(command, subcommand)}\n`;
    const flags = subcommand === undefined && ["rules", "packs", "config", "provenance", "remote", "engine", "merge-assist", "activation", "profile"].includes(command)
      ? ["--help", "-h", "help"]
      : ["--help", "-h"];
    for (const flag of flags) {
      const result = await captureStdout(() => run(flag));
      expect(result).toEqual({ exit: 0, stdout: expected });
    }
  });
});
