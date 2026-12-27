/** Which command answers each word of `rerail`, told apart by everything it writes when it refuses a bad argument with no usage after it. */
import { describe, expect, it } from "vitest";
import { useDispatch } from "./support/dispatch.js";

const REMOTE_USAGE = "Usage: rerail remote add <url> [--name <name>] [--label <machine label>] (--token-stdin | --token-file <file>) [--no-content] | list | remove <name|url> | status | push | exclude [--repo <dir>] | include [--repo <dir>]";
const SESSION_USAGE = "Usage: rerail session [<host> [<session-id>]] [--open]; inside Codex, rerail session uses CODEX_THREAD_ID";

describe("rerail's command dispatch", () => {
  const { checkout, folder, rerail, refuses } = useDispatch();

  it.each([
    [["setup", "--nope"], "Unknown setup option: --nope"],
    [["install", "--nope"], "Unknown install option: --nope"],
    [["install", "--refresh", "--remove"], "install --refresh takes no other options"],
    [["install", "--delete-data"], "install --delete-data goes with --remove"],
    [["install", "--keep-data"], "install --keep-data goes with --remove"],
    [["scan", "--nope"], "Unknown option: --nope"],
    [["scan", "--pack"], "--pack requires a value"],
    [["scan", "--paths-from"], "--paths-from requires a value"],
    [["settings", "--nope"], "Unknown option: --nope"],
    [["remote", "nope"], REMOTE_USAGE],
    [["session", "nope"], SESSION_USAGE],
    [["update", "nope"], "Unknown update action: nope"],
    [["update", "--channel"], "--channel requires an npm dist-tag"],
    [["version", "now"], "version takes no arguments"],
    [["-v", "now"], "-v takes no arguments"],
  ])("%j says so, and only that, and exits 1", (args, message) => {
    refuses(args, message, false);
  }, 60_000);

  it("bare rerail points a newcomer at rerail setup and rerail help, without the usage, and exits 1", () => {
    const run = rerail([]);
    expect(run.stderr).toBe("rerail: Missing command.\nTo get started, run rerail setup inside one of your repositories.\nrerail help lists every command.\n");
    expect(run.stdout).toBe("");
    expect(run.status).toBe(1);
  }, 60_000);

  it("scan asks for a Git checkout first, then refuses --base outside --scope git-diff", () => {
    refuses(["scan", "--repo", folder, "--scope", "repository", "--base", "x"], `${folder} is not inside a Git checkout`, false);
    refuses(["scan", "--repo", checkout, "--scope", "repository", "--base", "x"], "--base applies only to --scope git-diff", false);
  }, 60_000);
});
