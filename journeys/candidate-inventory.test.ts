import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { candidateSlashCommands, notShippedReason, slashCommandNames, usageLiterals, type ReleaseInventory } from "./support/inventories.js";
import { remoteCommit } from "./support/candidate-set.js";
import { commandsOfUsage } from "./support/inventories.js";

const LATEST: ReleaseInventory = { version: "0.2.1", commands: ["rules approve", "status"], slashCommands: ["rerail", "rerail-help"] };
const latest = async (): Promise<ReleaseInventory> => LATEST;

describe("what a release shipped, read from its source", () => {
  it("reads the usage lines a release's source spells out, and their command keys", () => {
    const source = [
      "function usage(): string {",
      "  return [",
      '    "Usage:",',
      '    "  rerail status",',
      '    "  rerail rules approve [<rule id | pack> …] [--repo <dir>]",',
      "    internalTesting(`Not part of the ${version} release:`),",
      '    "  rerail merge-assist settings [--hook-command \'<json argv>\' | --no-hook]   experimental: needs RERAIL_EXPERIMENTAL_MERGE_ASSIST=1",',
      "  ].join(\"\\n\");",
      "}",
      'throw new Error(`Usage: rerail daemon start [options]`);',
    ].join("\n");
    expect(commandsOfUsage(usageLiterals(source))).toEqual(["merge-assist settings", "rules approve", "status"]);
  });

  it("reads the slash commands a release's rerail-commands.ts lists", () => {
    const source = 'export const RERAIL_COMMANDS = [\n  { name: "rerail", description: "x" },\n  { name: "rerail-show-me", description: "y" },\n];\nconst other = { name: "not-a-command" };';
    expect(slashCommandNames(source)).toEqual(["rerail", "rerail-show-me"]);
  });

  it("reads the command keys of `rerail help` as the candidate prints it", () => {
    expect(commandsOfUsage("Usage:\n  rerail status\n  rerail remote list|status [--json]\n\nNot part of the 0.2.2 release:\n  rerail [--profile <name>] events   experimental: needs RERAIL_EXPERIMENTAL_EVENT_STREAM=1".split("\n"))).toEqual(["events", "remote list", "remote status", "status"]);
  });
});

describe("an item main has that the candidate lacks", () => {
  it("is skipped as not in the candidate's version when today's latest never had it", async () => {
    await expect(notShippedReason("command", "rules evidence", "0.2.2", latest)).resolves.toBe("rerail rules evidence is not in 0.2.2");
    await expect(notShippedReason("slash command", "rerail-new", "0.2.2", latest)).resolves.toBe("/rerail-new is not in 0.2.2");
  });

  it("fails as a regression when today's latest had it", async () => {
    await expect(notShippedReason("command", "status", "0.2.3-next.1", latest)).rejects.toThrow("regression: rerail status is in 0.2.1, today's latest, and not in the candidate 0.2.3-next.1");
    await expect(notShippedReason("slash command", "rerail-help", "0.2.3", latest)).rejects.toThrow(/regression: \/rerail-help is in 0\.2\.1/u);
  });
});

describe("the slash commands a candidate's set-up registered", () => {
  it("lists Rerail's command files for each host, and nothing else there", () => {
    const home = mkdtempSync(join(tmpdir(), "rerail-candidate-inventory-"));
    try {
      mkdirSync(join(home, ".claude", "commands"), { recursive: true });
      for (const name of ["rerail.md", "rerail-help.md", "my-own.md"]) writeFileSync(join(home, ".claude", "commands", name), "");
      mkdirSync(join(home, ".codex", "skills", "rerail-stop"), { recursive: true });
      mkdirSync(join(home, ".codex", "skills", "unrelated"), { recursive: true });
      expect(candidateSlashCommands({ home }, "claude-code")).toEqual(["rerail", "rerail-help"]);
      expect(candidateSlashCommands({ home }, "codex")).toEqual(["rerail-stop"]);
      expect(candidateSlashCommands({ home }, "cursor")).toEqual([]);
    } finally {
      rmSync(home, { recursive: true, force: true });
    }
  });
});

describe("a ref's commit on origin", () => {
  it("follows an annotated tag to its commit, and fetches it when the repository lacks it", async () => {
    const calls: string[][] = [];
    const commit = "c".repeat(40);
    const commonDir = mkdtempSync(join(tmpdir(), "journeys-tag-fetch-"));
    const git = async (_cwd: string, args: string[]): Promise<string> => {
      calls.push(args);
      if (args[0] === "ls-remote") return `${"t".repeat(40).replaceAll("t", "a")}\trefs/tags/v0.2.1\n${commit}\trefs/tags/v0.2.1^{}\n`;
      if (args[0] === "cat-file") throw new Error("fatal: Not a valid object name");
      if (args[0] === "rev-parse" && args[1] === "--is-shallow-repository") return "true\n";
      if (args[0] === "rev-parse" && args[1] === "--git-common-dir") return commonDir;
      if (args[0] === "rev-parse") return `${commit}\n`;
      return "";
    };
    try {
      expect(await remoteCommit(commonDir, "refs/tags/v0.2.1", git)).toBe(commit);
      expect(calls.find((args) => args[0] === "fetch")).toEqual(["fetch", "--quiet", "--no-tags", "--no-write-fetch-head", "--depth=1", "origin", commit]);
    } finally {
      rmSync(commonDir, { recursive: true, force: true });
    }
  });

  it("fails when origin has no such ref", async () => {
    await expect(remoteCommit("/nowhere", "refs/tags/v9.9.9", async () => "")).rejects.toThrow("git ls-remote origin refs/tags/v9.9.9 named no commit");
  });
});
