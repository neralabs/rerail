/** Which command answers each word of `rerail` while its experiment is off: those it gates refuse, naming the variable, and those that let a person see or remove what was kept answer. */
import { describe, expect, it, vi } from "vitest";
import { experimentOffMessage, type ExperimentalFeature } from "../../../src/engine/index.js";
import { useDispatch } from "./support/dispatch.js";

describe("rerail's command dispatch", () => {
  const { named, rerail, refuses } = useDispatch();

  it.each([
    [["remote", "add", "https://remote.example"], "REMOTE_SINK"],
    [["remote", "push"], "REMOTE_SINK"],
    [["events"], "EVENT_STREAM"],
    [["engine", "dump", "--rule", "rule.json"], "ENGINE_TOOLS"],
    [["engine", "asm", "program.rir"], "ENGINE_TOOLS"],
    [["engine", "sql", "store.sqlite", "request.json"], "ENGINE_TOOLS"],
    [["activate", "--file", "profile.jws", "--trust-root", "roots.json"], "ACTIVATION_PROFILES"],
    [["profile", "select"], "ACTIVATION_PROFILES"],
    [["--profile", "acme", "status"], "ACTIVATION_PROFILES"],
  ] as Array<[string[], ExperimentalFeature]>)("%j refuses while its experiment is off, naming the variable", (args, feature) => {
    vi.stubEnv(`RERAIL_EXPERIMENTAL_${feature}`, "0");
    refuses(args, experimentOffMessage(feature), false);
  }, 60_000);

  it("merge-assist refuses while its experiment is off, naming the variable", () => {
    vi.stubEnv("RERAIL_EXPERIMENTAL_MERGE_ASSIST", "0");
    const run = rerail(["merge-assist"]);
    expect(run).toMatchObject({ stdout: "", stderr: `● ${experimentOffMessage("MERGE_ASSIST")}\n`, status: 1 });
  }, 60_000);

  it.each([
    [["profile"]],
    [["profile", "status"]],
  ])("%j works while activation profiles are off, so a profile stored earlier, which still applies, can be seen", args => {
    vi.stubEnv("RERAIL_EXPERIMENTAL_ACTIVATION_PROFILES", "0");
    const run = rerail(args);
    expect(run).toMatchObject({ stdout: "No active Rerail customer profile.\n", stderr: "", status: 0 });
  }, 60_000);

  it("allows --profile with profile status and profile --help while activation profiles are off", () => {
    vi.stubEnv("RERAIL_EXPERIMENTAL_ACTIVATION_PROFILES", "0");
    const status = rerail(["--profile", "acme", "profile", "status"]);
    expect(status.stderr).not.toContain(experimentOffMessage("ACTIVATION_PROFILES"));
    const help = rerail(["--profile", "acme", "profile", "--help"]);
    expect(help.stdout).toMatch(/^Usage:\n  rerail \[--profile <name>\] profile /u);
    expect(help.stderr).toBe("");
    expect(help.status).toBe(0);
  }, 60_000);

  it.each([
    [["update", "--help"], "  rerail update"],
    [["packs", "update", "--help"], "  rerail packs update"],
  ])("%j answers with a --profile that cannot be loaded, which the command itself refuses", (args, expectedLine) => {
    vi.stubEnv("RERAIL_EXPERIMENTAL_ACTIVATION_PROFILES", "1");
    const help = rerail(["--profile", "missing", ...args]);
    expect(help.stdout).toMatch(/^Usage:\n/u);
    expect(help.stdout).toContain(expectedLine);
    expect(help.stderr).toBe("");
    expect(help.status).toBe(0);
    const run = rerail(["--profile", "missing", ...args.filter(argument => argument !== "--help")]);
    expect(run.stderr).toContain("missing");
    expect(run.status).toBe(1);
  }, 60_000);

  it.each([
    [["remote", "list"]],
    [["remote", "exclude", "--repo", named]],
    [["remote", "include", "--repo", named]],
  ])("%j works while the remote sink is off, so a remote added earlier can be seen and removed, and a repository opted out", args => {
    vi.stubEnv("RERAIL_EXPERIMENTAL_REMOTE_SINK", "0");
    const run = rerail(args);
    expect(run.stderr).toBe("");
    expect(run.status).toBe(0);
  }, 60_000);
});
