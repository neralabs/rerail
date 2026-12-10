import { describe, expect, it } from "vitest";
import { StartError, workspaceStartState } from "../../src/runtime/index.js";
import { makeCheckout } from "../support/checkout.js";

describe("workspaceStartState refuses", () => {
  it("a folder that is not a git checkout", async () => {
    const root = await makeCheckout({ git: false });
    const state = await workspaceStartState(root);
    expect(state.ok).toBe(false);
    expect(state.error).toBe(StartError.NotACheckout);
  });

  it("a checkout with no commits", async () => {
    const root = await makeCheckout({ commits: 0 });
    const state = await workspaceStartState(root);
    expect(state.ok).toBe(false);
    expect(state.error).toBe(StartError.NoCommits);
  });

  it("a bare repository", async () => {
    const root = await makeCheckout({ bare: true });
    const state = await workspaceStartState(root);
    expect(state.ok).toBe(false);
    expect(state.error).toBe(StartError.BareRepository);
  });

  it("a checkout whose home cannot be written", async () => {
    const root = await makeCheckout({ readOnlyHome: true });
    const state = await workspaceStartState(root);
    expect(state.ok).toBe(false);
    expect(state.error).toBe(StartError.HomeNotWritable);
  });
});
