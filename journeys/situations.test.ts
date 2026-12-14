import { describe, expect, it } from "vitest";
import { ADAPTER_CAPABILITIES } from "../src/engine/index.js";
import { JOURNEYS } from "./manifest.js";
import { observedWriteKind, situations } from "./support/situations.js";

describe("the situations a session can be in", () => {
  it("names where the session writes, what it writes with, and what came before", () => {
    expect(situations()).toEqual(expect.arrayContaining([
      "where:main-checkout", "where:linked-worktree", "where:other-worktree",
      "write:claude-code:edit-tool", "write:claude-code:shell", "write:cursor:edit-tool", "write:cursor:shell", "write:codex:edit-tool", "write:codex:shell", "write:git-command",
      "before:new", "before:clean", "before:old-violations",
      "sessions:one", "sessions:two",
      "install:fresh", "install:day-two", "install:upgraded-from-latest", "install:upgraded-from-older-release",
      "network:online", "network:offline", "network:registry-error",
    ]));
  });

  it("names how each coding agent with an adapter writes a file so that its hooks see it", () => {
    for (const [host, profile] of Object.entries(ADAPTER_CAPABILITIES)) expect(situations()).toContain(`write:${host}:${observedWriteKind(profile)}`);
  });

  it("lists each key once", () => {
    expect(new Set(situations()).size).toBe(situations().length);
  });

  it("is what every journey's situations name", () => {
    const unknown = JOURNEYS.flatMap((journey) => (journey.covers.situations ?? []).filter((key) => !situations().includes(key)).map((key) => `${journey.id}: ${key}`));
    expect(unknown).toEqual([]);
  });
});
