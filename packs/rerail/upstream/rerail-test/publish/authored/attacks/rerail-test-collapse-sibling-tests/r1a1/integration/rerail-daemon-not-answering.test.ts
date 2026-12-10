import { join } from "node:path";
import { describe, expect, test } from "vitest";
import {
  checkout,
  claudeStatus,
  listenAsDaemon,
  rerailSession,
  rerailSessionExit,
  startSetUp,
} from "./support/no-daemon.js";

describe("Rerail with a daemon that does not answer", () => {
  const notAnswering = "● Rerail is running, but its daemon did not answer in time.\n"
    + "  Ask again in a moment; if it keeps happening, run `rerail status` in a terminal.";

  test("the status line and rerail session say the daemon is not answering, not how to start it", async () => {
    const { root, env } = await checkout();
    const home = env.RERAIL_HOME!;
    startSetUp(root, join(home, "rerail.sqlite"));
    const daemon = await listenAsDaemon(home);
    try {
      expect(await claudeStatus(root, env)).toBe("R E R A I L ● not answering");
      expect(await rerailSession(root, env, ["cursor"])).toBe(notAnswering);
      expect(await rerailSession(root, env, ["claude-code", "abc"])).toBe(notAnswering);
      // Each reads once: these lines show no link, and without --open no page is wanted.
      expect(daemon.asked).toEqual(["/api/presentation", "/api/presentation", "/api/presentation"]);
    } finally {
      await daemon.close();
    }
  }, 30_000);

  test("rerail session --open asks the daemon again for the dashboard link after a read that did not answer", async () => {
    const { root, env } = await checkout();
    const home = env.RERAIL_HOME!;
    startSetUp(root, join(home, "rerail.sqlite"));
    // The daemon answers the second read, with an error here so no browser opens.
    const daemon = await listenAsDaemon(home, { "/healthz": 503 });
    try {
      expect(await rerailSessionExit(root, env, ["cursor", "--open"])).toEqual({ lines: notAnswering, code: 3 });
      expect(await rerailSessionExit(root, env, ["claude-code", "abc", "--open"])).toEqual({ lines: notAnswering, code: 3 });
      expect(daemon.asked).toEqual(["/api/presentation", "/healthz", "/api/presentation", "/healthz"]);
    } finally {
      await daemon.close();
    }
  }, 30_000);
});
