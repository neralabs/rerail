/** Which command answers each word of `rerail` that asks for help or for an answer: the usage it prints, and what it answers with. */
import { spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { describe, expect, it, vi } from "vitest";
import { PACKAGE_ROOT } from "../../../src/engine/index.js";
import { removeFolderSync } from "../../support/platform/remove-folder.js";
import { useDispatch } from "./support/dispatch.js";

describe("rerail's command dispatch", () => {
  const { checkout, rerail, usage } = useDispatch();

  it.each([["--help"], ["-h"], ["help"]])("update %s prints the update lines of rerail help and exits 0", flag => {
    const run = rerail(["update", flag]);
    expect(run.stdout).toBe(`Usage:\n${usage().split("\n").filter(line => line.startsWith("  rerail update")).join("\n")}\n`);
    expect(run.stdout).toContain("  rerail update check [--channel <tag>]\n");
    expect(run.stderr).toBe("");
    expect(run.status).toBe(0);
  }, 60_000);

  it("plans migration with the directly invoked core, not an older managed CLI", () => {
    const machine = mkdtempSync(join(tmpdir(), "rerail-direct-migrate-"));
    try {
      const older = join(machine, "older");
      mkdirSync(join(older, "dist", "cli"), { recursive: true });
      writeFileSync(join(older, "dist", "cli", "cli.js"), 'process.stdout.write("older managed CLI\\n"); process.exitCode = 9;\n');
      writeFileSync(join(machine, "update-state.json"), JSON.stringify({
        schemaVersion: 1, channel: "canary", current: { version: "0.2.7", packageRoot: older },
      }));
      const run = spawnSync(process.execPath, [
        "--import", "tsx", join(PACKAGE_ROOT, "src/cli/cli.ts"), "migrate", "--dry-run", "--only", "repository-packs", "--json", "--repo", checkout,
      ], { cwd: PACKAGE_ROOT, encoding: "utf8", env: { ...process.env, RERAIL_HOME: machine, RERAIL_AUTOSTART: "0" } });
      expect(run.stderr).toBe("");
      expect(run.status).toBe(0);
      expect(JSON.parse(run.stdout).schema).toBe("rerail.migrate/1");
    } finally {
      removeFolderSync(machine);
    }
  }, 60_000);

  it.each([
    [["state", "--help"], "  rerail state [--set-up | --never-started]"],
    [["manage", "--help"], "  rerail manage [--print]"],
    [["status", "--help"], "  rerail status"],
    [["version", "--help"], "  rerail version"],
    [["session", "-h"], "  rerail session [<host> [<session-id>]] [--open]"],
    [["start", "--help"], "  rerail start "],
    [["stop", "-h"], "  rerail stop "],
    [["daemon", "--help"], "  rerail daemon start "],
    [["daemon", "start", "--help"], "  rerail daemon start "],
    [["daemon", "stop", "--help"], "  rerail daemon stop"],
    [["seed", "--help"], "  rerail seed"],
    [["scope", "--help"], "  rerail scope delete "],
    [["update", "check", "--help"], "  rerail update check [--channel <tag>]"],
    [["update", "status", "--help"], "  rerail update status"],
    [["events", "--help"], "  rerail [--profile <name>] events "],
    [["activate", "--help"], "  rerail [--profile <name>] activate --file "],
    [["rules", "migrate", "--help"], "  rerail rules migrate "],
  ] as Array<[string[], string]>)("%j prints command usage on stdout and exits 0", (args, expectedLine) => {
    vi.stubEnv("RERAIL_EXPERIMENTAL_EVENT_STREAM", "0");
    vi.stubEnv("RERAIL_EXPERIMENTAL_ACTIVATION_PROFILES", "0");
    const run = rerail(args);
    const command = `  rerail ${args.slice(0, -1).join(" ")}`;
    const lines = usage().split("\n").filter(line => {
      const direct = line.replace("  rerail [--profile <name>] ", "  rerail ");
      return direct === command || direct.startsWith(`${command} `);
    });
    expect(run.stdout).toBe(`Usage:\n${lines.join("\n")}\n`);
    expect(run.stdout).toContain(expectedLine);
    expect(run.stderr).toBe("");
    expect(run.status).toBe(0);
  }, 60_000);

  // The one case that runs the built `dist/` (the event stream is a child process), so it needs `npm run build`.
  // Two real runs of the CLI, past argument parsing: allow for a slow Windows runner.
  it("start asks set-up's sessions question about sessions like the one it is read in only with --relay", { timeout: 60_000 }, () => {
    const relayed = rerail(["start", "--repo", checkout, "--relay"]);
    expect(relayed.stdout).toContain("OK for Rerail to read coding agent sessions like this one?");
    // Piped without --relay, no coding agent need be relaying it.
    const piped = rerail(["start", "--repo", checkout]);
    expect(piped.stdout).toContain("OK for Rerail to read your coding agent sessions?");
  });

  it("events answers on the event protocol, whatever its arguments", () => {
    const run = rerail(["events", "--nope"], "nope\n");
    expect(run.stdout).toBe(`${JSON.stringify({ eventId: null, error: { code: "unsupported-version", message: "Expected RERAIL-EVENTS/1" } })}\n`);
    expect(run.stderr).toBe("");
    expect(run.status).toBe(0);
  }, 60_000);
});
