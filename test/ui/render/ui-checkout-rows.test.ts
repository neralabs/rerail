import { describe, expect, it } from "vitest";
import { checkoutRows, type RepositoryCheckout } from "../../../ui/render/repos.js";

const checkout = (checkoutPath: string, extra: Partial<RepositoryCheckout> = {}): RepositoryCheckout => ({
  checkoutPath, main: false, branch: null, state: "started", onlyHere: [], ...extra,
});
const rule = (ruleId: string) => ({ ruleId, fileName: `${ruleId}.md` });

describe("the repository menu's checkouts", () => {
  it("names each by its folder, says what it is, its branch and its rules only it holds, and checks the scoped one", () => {
    const rows = checkoutRows([
      checkout("/src/app", { main: true, branch: "main" }),
      checkout("/src/app-feat/", { branch: "feat/x", onlyHere: [rule("a")] }),
      checkout("C:\\work\\app-fix", { branch: "detached at abc1234", onlyHere: [rule("a"), rule("b")] }),
      checkout("/plain"),
    ], "/src/app-feat/");
    expect(rows).toEqual([
      { checkoutPath: "/src/app", label: "app", line: "main checkout · main", selected: false },
      { checkoutPath: "/src/app-feat/", label: "app-feat", line: "worktree · feat/x · 1 rule only here", selected: true },
      { checkoutPath: "C:\\work\\app-fix", label: "app-fix", line: "worktree · detached at abc1234 · 2 rules only here", selected: false },
      { checkoutPath: "/plain", label: "plain", line: "worktree", selected: false },
    ]);
  });

  it("checks none while the page shows the whole repository", () => {
    expect(checkoutRows([checkout("/src/app", { main: true })], null).map(row => row.selected)).toEqual([false]);
  });
});
