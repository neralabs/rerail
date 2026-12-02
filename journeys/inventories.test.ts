import { describe, expect, it } from "vitest";
import { ADAPTER_CAPABILITIES } from "../src/engine/index.js";
import { cliCommands, hosts, routes, skills, slashCommands } from "./support/inventories.js";

describe("the inventories of what the product ships", () => {
  it("lists the CLI commands the usage text documents, one key per subcommand", () => {
    const commands = cliCommands();
    expect(commands).toEqual(expect.arrayContaining(["status", "daemon start", "daemon stop", "remote list", "remote status", "rules test", "update check", "events"]));
    expect([...commands].sort()).toEqual(commands);
    expect(new Set(commands).size).toBe(commands.length);
  });

  it("keeps flags, placeholders and optional words out of the command keys", () => {
    for (const command of cliCommands()) expect(command).toMatch(/^[a-z][a-z-]*( [a-z][a-z-]*)*$/u);
    expect(cliCommands()).toContain("packs");
    expect(cliCommands()).not.toContain("packs list");
  });

  it("lists the skills with a SKILL.md, plus the plugins' install skill", () => {
    expect(skills()).toEqual(["install", "rerail-bug-report", "rerail-create"]);
  });

  it("lists the slash commands of the catalog", () => {
    expect(slashCommands()).toContain("rerail-create");
  });

  it("lists the dashboard API routes as method and path", () => {
    expect(routes()).toEqual(expect.arrayContaining(["GET /api/violations", "PUT /api/repository/attachments"]));
  });

  it("lists the hosts that have an adapter", () => {
    expect(hosts()).toEqual(Object.keys(ADAPTER_CAPABILITIES));
  });
});
