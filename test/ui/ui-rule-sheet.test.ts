import { afterEach, describe, expect, it, vi } from "vitest";
import {
  ASK, ASK_OPEN, LOG_NOTE, agentSeesHint, agentSeesPrompt, askHint, askPrompt,
  canDelete, canMoveToRepo, canRemoveLocalCopy, checkoutTargetLabel, cleanLocalCopyFailedText, cleanLocalCopyText, cleanWaitNote,
  deleteConsequences, editedCopyNote, fmtDay, libraryAttachments, modeFailedText, modeSetText,
  moveAllToRepoText, movePromptNote, moveToRepoFailedText, moveToRepoText, splitPath,
} from "../../ui/render/rule-sheet-model.js";
import { renderPanel } from "../../ui/render/panel.js";
import { sheetState } from "../../ui/render/rule-sheet-actions.js";
import { showTab } from "../../ui/render/rule-control.js";
import { data, setScope, ui } from "../../ui/state.js";
import { createSuggestions, render as renderCreate } from "../../ui/views/create.js";
import { render as renderPack } from "../../ui/views/pack.js";
import { installDom } from "./support/dom-stub.js";

const RULE = { id: "lib:no-raw-fetch", title: "No raw fetch", scope: "src/**/*.ts", mode: "Steer" };

const folderState = (folder: string, kind: string, id: string) => ({ folder, on: true, mode: "steer", source: { kind, id } });
const stored = (origin: "user" | "pack", states: object[]) => ({ origin, folderStates: states });

describe("the Edit with coding agent prompts", () => {
  it("offers one prompt per chip, each asking Rerail about the rule by id", () => {
    const prompts = ASK.map(([intent]) => askPrompt(RULE, intent));
    expect(new Set(prompts).size).toBe(ASK.length);
    for (const prompt of prompts) {
      expect(prompt.startsWith("Using Rerail, ")).toBe(true);
      expect(prompt).toContain(`"${RULE.id}"`);
    }
  });

  it("leaves the change prompts open for the person to finish, and closes the question", () => {
    for (const [intent] of ASK) {
      const prompt = askPrompt(RULE, intent);
      expect(prompt.endsWith(": ")).toBe(ASK_OPEN[intent] === true);
    }
  });

  it("states the current scope and mode in the prompts that change them", () => {
    expect(askPrompt(RULE, "scope")).toContain("Currently it applies to: src/**/*.ts. Show me");
    expect(askPrompt({ ...RULE, scope: "Every file in the repository." }, "scope")).toContain("repository. Show me");
    expect(askPrompt(RULE, "delivery")).toContain("Currently, on a violation: Steer.");
  });

  it("hands the edited agent text to the coding agent verbatim, trimmed", () => {
    const prompt = agentSeesPrompt(RULE.id, "  Use the api client instead.\n");
    expect(prompt.startsWith(`Using Rerail, update the rule "${RULE.id}"`)).toBe(true);
    expect(prompt.endsWith("to: Use the api client instead.")).toBe(true);
  });
});

describe("the What the agent sees hint", () => {
  const reaches = "Reaches open sessions once your agent saves it.";
  const copy = "Added to Custom rules as your edited copy. This one turns off.";

  it.each([
    [{ copy: false, log: false }, reaches],
    [{ copy: false, log: true }, LOG_NOTE],
    [{ copy: true, log: false }, `${copy} ${reaches}`],
    [{ copy: true, log: true }, `${copy} ${LOG_NOTE}`],
    [{ copy: null, log: false }, ""],
    [{ copy: null, log: true }, ""],
  ])("for %j says what saving does", (rule, hint) => {
    expect(agentSeesHint(rule)).toBe(hint);
  });
});

describe("the prompt box's hint", () => {
  it("says a change applies once saved, first that a pack rule's edit is a copy, and nothing while pending", () => {
    expect(askHint({ copy: false })).toBe("Applies in open sessions once your agent saves it.");
    expect(askHint({ copy: true })).toBe("Added to Custom rules as your edited copy. This one turns off. Applies in open sessions once your agent saves it.");
    expect(askHint({ copy: null })).toBe("");
  });
});

describe("dates on the sheet", () => {
  it("show the year", () => {
    expect(fmtDay(Date.UTC(2026, 8, 3, 12))).toBe("Sep 3, 2026");
    expect(fmtDay(Date.UTC(2025, 11, 31, 12))).toBe("Dec 31, 2025");
  });

  it("read as a dash when the daemon has none", () => {
    expect(fmtDay(null)).toBe("–");
    expect(fmtDay(undefined)).toBe("–");
  });
});

describe("Delete on the sheet", () => {
  it("is offered for a rule created by you that is added here on its own", () => {
    expect(canDelete(stored("user", [folderState("", "library_rule", "lib:no-raw-fetch")]))).toBe(true);
  });

  it("is not offered for a rule that comes from a pack", () => {
    expect(canDelete(stored("pack", [folderState("", "pack", "typescript")]))).toBe(false);
    expect(canDelete(stored("pack", [folderState("", "rerail_rule", "typescript:no-any")]))).toBe(false);
  });

  it("removes the rule at every folder it is added at, and only its library attachments", () => {
    const rule = stored("user", [
      folderState("", "library_rule", "lib:x"),
      folderState("packages/web", "library_rule", "lib:x"),
      folderState("packages/api", "pack", "typescript"),
    ]);
    expect(libraryAttachments(rule)).toEqual([
      { sourceKind: "library_rule", sourceId: "lib:x", folder: "" },
      { sourceKind: "library_rule", sourceId: "lib:x", folder: "packages/web" },
    ]);
  });

  it("says what happens to past violations only when there are some, and suggests Off only for a rule that is on", () => {
    const none = deleteConsequences({ repo: "storefront", pastViolations: 0, on: false });
    const one = deleteConsequences({ repo: "storefront", pastViolations: 1, on: true });
    const many = deleteConsequences({ repo: "storefront", pastViolations: 12, on: true });
    expect(none).toHaveLength(2);
    expect(one).toHaveLength(4);
    expect(one.some(line => line.includes("1 past violation stays"))).toBe(true);
    expect(many.some(line => line.includes("12 past violations stay"))).toBe(true);
    expect(none.every(line => !line.includes("turn it off"))).toBe(true);
  });
});

describe("a violation's location", () => {
  it.each([
    ["src/api/client.ts", { file: "client.ts", dir: "src/api" }],
    ["README.md", { file: "README.md", dir: "" }],
    [null, { file: "", dir: "" }],
  ])("%s splits into file and folder", (path, parts) => {
    expect(splitPath(path)).toEqual(parts);
  });
});

describe("Places to start on Create a rule", () => {
  const packs = [{ id: "typescript", name: "TypeScript" }, { id: "react", name: "React" }];
  const recommendation = (packId: string) => ({ packId, folder: "", reason: "fits" });

  it("suggests only recommended packs that are not added", () => {
    const attached = new Map([["typescript", [""]]]);
    expect(createSuggestions([recommendation("typescript"), recommendation("react")], attached, packs))
      .toEqual([{ packId: "react", name: "React", reason: "fits" }]);
  });

  it("is empty before recommendations, rules, or packs arrive, and skips packs it does not know or repeats", () => {
    expect(createSuggestions(null, new Map(), packs)).toEqual([]);
    expect(createSuggestions([recommendation("react")], null, packs)).toEqual([]);
    expect(createSuggestions([recommendation("react")], new Map(), null)).toEqual([]);
    expect(createSuggestions([recommendation("unknown"), recommendation("react"), { ...recommendation("react"), folder: "web" }], new Map(), packs))
      .toEqual([{ packId: "react", name: "React", reason: "fits" }]);
  });
});

describe("Create a rule page copy", () => {
  afterEach(() => {
    vi.unstubAllGlobals();
    setScope(null);
    data.repository = null;
    data.recommendations = null;
    data.attachedPacks = new Map();
    data.packs = [];
  });

  it("says new rules go in the repo's .rerail/rules folder and does not offer keeping one on this computer", () => {
    const root = installDom();
    data.repository = { setUp: true, name: "storefront" };
    data.recommendations = [];
    data.attachedPacks = new Map();
    data.packs = [];
    setScope({ repository: "repo-1" });

    renderCreate(root);

    expect(root.textContent).toContain("A new rule goes in storefront’s .rerail/rules folder, shared through Git once committed, and is listed in Custom rules.");
    expect(root.textContent).not.toMatch(/on this computer/iu);
    expect(root.textContent).not.toMatch(/asks which you want/iu);

    // Without a named repository, it falls back to "the repo’s".
    data.repository = null;
    renderCreate(root);
    expect(root.textContent).toContain("A new rule goes in the repo’s .rerail/rules folder, shared through Git once committed, and is listed in Custom rules.");
  });
});

describe("the toasts of a mode change", () => {
  const named = (name: string, message = "") => Object.assign(new Error(message), { name });

  it("says the change in one line, without the rule's title", () => {
    expect(modeSetText("Steer", "Log")).toBe("Changed from Steer to Log");
    expect(modeSetText("Log", "Steer")).toBe("Changed from Log to Steer");
  });

  it("says why a change did not save in plain words, never the request and its answer", () => {
    expect(modeFailedText("Log", named("Unreachable", "Failed to fetch"), 0)).toBe("Couldn’t change to Log. Can’t reach Rerail; check that it’s running.");
    // A bug in the page throws a TypeError of its own: it is not taken for Rerail being down.
    expect(modeFailedText("Log", new TypeError("x is undefined"), 0)).toBe("Couldn’t change to Log. Try again.");
    expect(modeFailedText("Log", named("WriteTimeout", "the daemon did not answer within 30 s"), 0)).toBe("Couldn’t change to Log. Rerail didn’t respond. Try again.");
    expect(modeFailedText("Steer", new Error("PUT /api/repository/settings answered 500: {\"error\":\"boom\"}"), 0)).toBe("Couldn’t change to Steer. Try again.");
  });

  it("keeps the words that say why and what to do", () => {
    expect(modeFailedText("Steer", named("DatabaseBusy", "another Rerail process is writing; try again in a moment"), 0))
      .toBe("Couldn’t change to Steer. Another Rerail process is writing; try again in a moment.");
    expect(modeFailedText("Steer", named("AccessRequired", "Open the dashboard with rerail manage"), 0)).toBe("Couldn’t change to Steer. Open the dashboard with rerail manage.");
  });

  it("says a change made but not confirmed on the disk in the daemon's words, as no failure", () => {
    expect(modeFailedText("Log", named("NotOnDisk", "The change was made, but Rerail could not confirm it is on the disk (EIO)."), 0))
      .toBe("The change was made, but Rerail could not confirm it is on the disk (EIO).");
  });

  it("says when only some of the rule's folders changed", () => {
    expect(modeFailedText("Log", named("Unreachable", "Failed to fetch"), 1)).toBe("Couldn’t change every folder to Log. Try again.");
  });
});

describe("Move to repo and Remove local copy model helpers", () => {
  const named = (name: string, message = "") => Object.assign(new Error(message), { name });

  it("allows moving only enabled, non-copied library rules when scoped to a checkout", () => {
    const movable = { ...stored("user", [folderState("", "library_rule", "local:a")]), enabled: true, copiedFromRuleId: null };
    const turnedOff = { ...movable, enabled: false };
    const editedCopy = { ...stored("user", [folderState("", "library_rule", "local:b")]), enabled: true, copiedFromRuleId: "typescript:no-any" };
    const repoRule = { ...stored("pack", [folderState("", "pack", "worktree")]), enabled: true, copiedFromRuleId: null };
    expect(canMoveToRepo(movable)).toBe(true);
    expect(canMoveToRepo(movable, true)).toBe(true);
    expect(canMoveToRepo(movable, false)).toBe(false);
    expect(canMoveToRepo(turnedOff)).toBe(false);
    expect(canMoveToRepo(editedCopy)).toBe(false);
    expect(canMoveToRepo(repoRule)).toBe(false);
    expect(editedCopyNote("eslint-no-console"))
      .toBe("Edited copy of eslint-no-console. Stays on this computer until .rerail holds rule settings.");
  });

  it("allows removing a local copy only for pack/repo rules that report hasLocalFallback when scoped to a checkout", () => {
    expect(canRemoveLocalCopy({ ...stored("pack", [folderState("", "pack", "worktree")]), hasLocalFallback: true })).toBe(true);
    expect(canRemoveLocalCopy({ ...stored("pack", [folderState("", "pack", "worktree")]), hasLocalFallback: true }, false)).toBe(false);
    expect(canRemoveLocalCopy({ ...stored("pack", [folderState("", "pack", "worktree")]), hasLocalFallback: false })).toBe(false);
    expect(canRemoveLocalCopy(stored("pack", [folderState("", "pack", "worktree")]))).toBe(false);
    expect(canRemoveLocalCopy({ ...stored("user", [folderState("", "library_rule", "local:a")]), hasLocalFallback: true })).toBe(false);
  });

  it("formats Move to repo success, batch summary, prompt note, and error toasts clearly, including checkout and branch", () => {
    expect(checkoutTargetLabel("/work/storefront", "main")).toBe("storefront (main)");
    expect(checkoutTargetLabel("/work/storefront", "detached at a1b2c3d")).toBe("storefront (detached at a1b2c3d)");
    expect(checkoutTargetLabel("/work/storefront", null)).toBe("storefront");
    expect(checkoutTargetLabel(null, "main")).toBe("");

    expect(movePromptNote("/work/storefront", "main"))
      .toBe("Move this rule into .rerail/rules in storefront (main) to share it with your team through Git.");
    expect(movePromptNote("/work/storefront", null))
      .toBe("Move this rule into .rerail/rules in storefront to share it with your team through Git.");
    expect(movePromptNote(null, null))
      .toBe("Move this rule into .rerail/rules to share it with your team through Git.");

    expect(moveToRepoText({ relativePath: ".rerail/rules/no-raw-fetch.json", checkoutPath: "/work/storefront", branch: "main", alreadyInRepo: false, warnings: [] }))
      .toBe("Moved to .rerail/rules/no-raw-fetch.json in storefront (main) — commit it to share with your team.");
    expect(moveToRepoText({ relativePath: ".rerail/rules/no-raw-fetch.json", checkoutPath: "/work/storefront", alreadyInRepo: false, warnings: [] }))
      .toBe("Moved to .rerail/rules/no-raw-fetch.json in storefront — commit it to share with your team.");
    expect(moveToRepoText({ relativePath: ".rerail/rules/no-raw-fetch.json", checkoutPath: "C:\\work\\storefront\\", alreadyInRepo: false, warnings: [] }))
      .toBe("Moved to .rerail/rules/no-raw-fetch.json in storefront — commit it to share with your team.");
    expect(moveToRepoText({ relativePath: ".rerail/rules/no-raw-fetch.json", alreadyInRepo: false, warnings: [] }))
      .toBe("Moved to .rerail/rules/no-raw-fetch.json — commit it to share with your team.");
    expect(moveToRepoText({ relativePath: ".rerail/rules/no-raw-fetch.json", alreadyInRepo: false, warnings: ["Scoped manually."] }))
      .toBe("Moved to .rerail/rules/no-raw-fetch.json — commit it to share with your team. Scoped manually.");
    expect(moveToRepoText({ relativePath: ".rerail/rules/no-raw-fetch.json", alreadyInRepo: true, warnings: [] }))
      .toBe("Already in .rerail/rules/no-raw-fetch.json.");
    expect(moveToRepoText({ relativePath: ".rerail/rules/no-raw-fetch.json", checkoutPath: "/work/storefront", branch: "feat/x", alreadyInRepo: true, warnings: [] }))
      .toBe("Already in .rerail/rules/no-raw-fetch.json in storefront (feat/x).");

    expect(moveAllToRepoText({ moved: 3, alreadyInRepo: 0, failed: 0, checkoutPath: "/work/storefront", branch: "main" }))
      .toBe("Moved 3 rules to .rerail/rules/ in storefront (main) — commit them to share with your team.");
    expect(moveAllToRepoText({ moved: 1, alreadyInRepo: 1, failed: 0, checkoutPath: "/work/storefront", branch: "main" }))
      .toBe("Moved 1 rule to .rerail/rules/ in storefront (main) (1 already in repo) — commit it to share with your team.");
    expect(moveAllToRepoText({ moved: 2, alreadyInRepo: 0, failed: 1, checkoutPath: "/work/storefront", branch: "main" }))
      .toBe("Moved 2 rules to .rerail/rules/ in storefront (main); 1 couldn’t be moved. Commit the moved rules and check the rest.");
    expect(moveAllToRepoText({ moved: 0, alreadyInRepo: 2, failed: 0, checkoutPath: "/work/storefront", branch: null }))
      .toBe("All 2 rules are already in .rerail/rules/ in storefront.");
    expect(moveAllToRepoText({ moved: 0, alreadyInRepo: 0, failed: 2, checkoutPath: "/work/storefront", branch: "main" }))
      .toBe("Couldn’t move any of the 2 rules to repo. Try again.");

    const apiRefusal = Object.assign(new Error("POST /api/library-rules/x/move answered 409: ..."), {
      apiMessage: 'Git ignores ".rerail/rules/x.json"; unignore .rerail/rules/ first.',
    });
    expect(moveToRepoFailedText(apiRefusal))
      .toBe('Couldn’t move to repo. Git ignores ".rerail/rules/x.json"; unignore .rerail/rules/ first.');
    expect(moveToRepoFailedText(named("Unreachable", "Failed to fetch")))
      .toBe("Couldn’t move to repo. Can’t reach Rerail; check that it’s running.");
    expect(moveToRepoFailedText(new Error("unexpected"))).toBe("Couldn’t move to repo. Try again.");
  });

  it("formats Remove local copy outcomes, merge-wait notes, diverged copies, and failures clearly", () => {
    expect(cleanLocalCopyText({ cleaned: true, detachedOnly: false }))
      .toBe("Removed local copy. This repo now uses the file in .rerail/rules.");
    expect(cleanLocalCopyText({ cleaned: true, detachedOnly: true }))
      .toBe("Removed local copy from this repo. Still kept for other repos.");
    expect(cleanLocalCopyText({ cleaned: false, waitingForMerge: { defaultBranch: "refs/heads/main", reason: "not on main" } }))
      .toBe("Not on main yet. Merge .rerail/rules/ first, or choose Remove anyway.");
    expect(cleanLocalCopyText({ cleaned: false, waitingForMerge: { defaultBranch: "refs/remotes/origin/main", reason: "diverged", diverged: true } }))
      .toBe("The file on origin/main differs from your local copy. Review the difference, or choose Remove anyway.");
    expect(cleanLocalCopyText({ cleaned: false, waitingForMerge: { defaultBranch: null, reason: "no default branch" } }))
      .toBe("No default branch found to confirm merge. Commit .rerail/rules/ first, or choose Remove anyway.");
    expect(cleanWaitNote({ defaultBranch: "refs/remotes/origin/main" }))
      .toBe("Not on origin/main yet. Commit, merge, and run git fetch first, or remove your local copy now.");
    expect(cleanWaitNote({ defaultBranch: "refs/heads/main" }))
      .toBe("Not on main yet. Commit, merge, and run git fetch first, or remove your local copy now.");
    expect(cleanWaitNote({ defaultBranch: "refs/remotes/origin/main", diverged: true }))
      .toBe("The file on origin/main differs from your local copy. Review the difference, or remove your local copy anyway.");
    expect(cleanWaitNote({ defaultBranch: null }))
      .toBe("No default branch found to confirm merge. Keep the local copy until teammates have .rerail/rules/, or remove it now.");

    const apiRefusal = Object.assign(new Error("409"), { apiMessage: 'Rule "x" is not in .rerail/rules/ yet.' });
    expect(cleanLocalCopyFailedText(apiRefusal))
      .toBe('Couldn’t remove local copy. Rule "x" is not in .rerail/rules/ yet.');
  });
});

describe("rule sheet rendering", () => {
  function ruleEntry(id: string, overrides: Record<string, unknown> = {}): Record<string, unknown> {
    return {
      kind: "code",
      rule: { id, title: "No raw fetch", description: "Use the api client.", mode: "steer", clauses: [{ violation: { message: "Use api client." } }] },
      enabled: true,
      origin: "user",
      source: { kind: "library_rule", id, packId: null },
      languages: [],
      folders: [""],
      folderStates: [{ folder: "", on: true, mode: "steer", suppressions: "honour", suppressionsSource: { by: "rule-default" }, source: { kind: "library_rule", id, packId: null } }],
      mixed: false,
      addedAt: 1_700_000_000_000,
      updatedAt: null,
      copiedFromRuleId: null,
      hasLocalFallback: false,
      configError: null,
      inactive: null,
      ...overrides,
    };
  }

  afterEach(() => {
    vi.unstubAllGlobals();
    setScope(null);
    data.rules = new Map();
    data.packs = [];
    data.rulesAnswered = false;
    data.packsAnswered = false;
    data.repository = null;
    data.checkoutBranch = null;
    data.loaded = false;
    data.accessRequired = false;
    ui.view = "overview";
    ui.query = "";
    ui.panel = null;
    sheetState.ruleId = null;
    sheetState.movingId = null;
    sheetState.cleaningId = null;
    sheetState.cleanWait = null;
    showTab("one");
  });

  it("says only the selected rule is off when another rule is on", () => {
    const root = installDom();
    data.rules = new Map([
      ["local:off", ruleEntry("local:off", {
        enabled: false,
        folderStates: ["", "packages/web"].map(folder => ({ ...folderState(folder, "library_rule", "local:off"), on: false })),
      })],
      ["local:on", ruleEntry("local:on")],
    ]);
    ui.panel = { kind: "rule", id: "local:off" };

    renderPanel(root);

    // The sentence under Off | Log only | Steer says it, with Off pressed; the counts add no second line.
    expect(root.textContent).toContain("Rerail doesn’t check this rule, so nothing is sent to your coding agent.");
    expect(root.findButtons("setenf").filter(b => b.getAttribute("aria-pressed") === "true").map(b => b.getAttribute("data-i"))).toEqual(["off"]);
    expect(root.textContent).not.toContain("It sees and steers nothing.");
  });

  it("heads the sheet with the rule's tag, Off | Log only | Steer pressed as it is set, and what that means", () => {
    const root = installDom();
    data.rules = new Map([
      ["local:steer", ruleEntry("local:steer")],
      ["local:log", ruleEntry("local:log", { rule: { ...ruleEntry("local:log").rule as object, mode: "log" } })],
    ]);
    const pressed = () => root.findButtons("setenf").filter(b => b.getAttribute("aria-pressed") === "true").map(b => b.getAttribute("data-i"));
    const tag = () => root.findAll(node => node.className.startsWith("enfchip"))[0]?.textContent;

    ui.panel = { kind: "rule", id: "local:steer" };
    renderPanel(root);
    expect(root.findButtons("setenf").map(b => b.textContent)).toEqual(["Off", "Log only", "Steer"]);
    expect(pressed()).toEqual(["steer"]);
    expect(tag()).toBe("Steer");
    expect(root.textContent).toContain("Rerail tells your coding agent when this rule is broken, from its next edit.");
    expect(root.textContent).toContain("What your coding agent is told");
    // The steer as the agent reads it: Rerail's lines around the rule's message and id.
    expect(root.textContent).toContain("Rerail found 1 problem in your last edit:");
    expect(root.textContent).toContain("Use api client. [local:steer]");
    // No switch in the sheet: the control replaces it.
    expect(root.findAll(node => node.getAttribute("role") === "switch")).toHaveLength(0);

    ui.panel = { kind: "rule", id: "local:log" };
    renderPanel(root);
    expect(pressed()).toEqual(["log"]);
    expect(tag()).toBe("Log only");
    expect(root.textContent).toContain("Rerail sees its violations for you to review. Nothing is sent to your coding agent.");
    expect(root.textContent).toContain("What your coding agent would be told");
  });

  it("holds a rule whose options don't apply at Off, says why in words with Rerail's reason under Details, and offers the fix", () => {
    const root = installDom();
    data.rules = new Map([["local:broken", ruleEntry("local:broken", { configError: "config.max: must be a whole number" })]]);
    ui.panel = { kind: "rule", id: "local:broken" };
    renderPanel(root);

    const buttons = root.findButtons("setenf");
    expect(buttons.filter(b => b.getAttribute("aria-pressed") === "true").map(b => b.getAttribute("data-i"))).toEqual(["off"]);
    expect(buttons.every(b => b.getAttribute("aria-disabled") === "true")).toBe(true);
    expect(root.textContent).toContain("This rule isn’t running: its options don’t apply.");
    expect(root.textContent).toContain("Once they’re fixed, it’s back to Steer. Nothing is sent to your coding agent until then.");
    expect(root.textContent).toContain("config.max: must be a whole number");
    expect(root.findButtons("askfix").map(b => b.textContent)).toEqual(["Fix with coding agent"]);
    expect(askPrompt({ ...RULE, reason: "Its options don't apply: config.max: must be a whole number" }, "fix"))
      .toBe(`Using Rerail, fix the rule "${RULE.id}" (${RULE.title}) so it runs again. Its options don't apply: config.max: must be a whole number. Show me the change before saving.`);
  });

  it("shows on How it works how Rerail checks the rule, where it applies, and its file", () => {
    const root = installDom();
    data.rules = new Map([["local:scoped", ruleEntry("local:scoped", {
      rule: { ...ruleEntry("local:scoped").rule as object, scope: { include: ["src/**/*.ts"], exclude: ["src/**/*.test.ts"] } },
    })]]);
    ui.panel = { kind: "rule", id: "local:scoped" };
    showTab("how");
    renderPanel(root);
    expect(root.textContent).toContain("Rerail runs this rule on each file your coding agent edits, as it edits it.");
    expect(root.textContent).toContain("TypeScript files in src, except tests.");
    expect(root.textContent).toContain("The rule, as JSON");
    expect(root.textContent).toContain(".rerail/rules/local:scoped.json".split("/").pop()!);
    expect(root.findButtons("rulecopy").map(b => b.textContent)).toEqual(["Copy"]);
    // Overview's parts are on the other tab.
    expect(root.textContent).not.toContain("What your coding agent is told");
  });

  it("renders Move to repo when scoped to a checkout with target checkout and branch, and explains why edited copies, turned-off rules, or repo-only scope cannot move", () => {
    const root = installDom();
    data.repository = { setUp: true, repositoryKey: "repo-1", name: "storefront" };
    data.checkoutBranch = "feat/rules";
    data.loaded = true;
    data.rules = new Map([
      ["local:movable", ruleEntry("local:movable")],
      ["local:copy", ruleEntry("local:copy", { copiedFromRuleId: "eslint-no-console" })],
      ["local:off", ruleEntry("local:off", { enabled: false })],
    ]);

    setScope({ repository: "repo-1", checkout: "/work/storefront" });
    ui.panel = { kind: "rule", id: "local:movable" };
    // Source, with its actions, is on How it works.
    showTab("how");
    renderPanel(root);
    const moveButtons = root.findButtons("movetorepo");
    expect(moveButtons).toHaveLength(1);
    expect(moveButtons[0]!.textContent).toBe("Move to repo");
    expect(moveButtons[0]!.getAttribute("data-i")).toBe("local:movable");
    expect(root.textContent).toContain("Move this rule into .rerail/rules in storefront (feat/rules) to share it with your team through Git.");
    expect(root.findButtons("cleanlocal")).toHaveLength(0);

    // Repository-only scope (no checkout) shows muted note and no Move button.
    ui.scope = { repository: "repo-1", checkout: null };
    renderPanel(root);
    expect(root.findButtons("movetorepo")).toHaveLength(0);
    expect(root.textContent).toContain("Open a checkout of this repo to move this rule into .rerail/rules.");

    // Edited copy of a By Rerail rule explains why it stays on this computer.
    setScope({ repository: "repo-1", checkout: "/work/storefront" });
    ui.panel = { kind: "rule", id: "local:copy" };
    renderPanel(root);
    expect(root.findButtons("movetorepo")).toHaveLength(0);
    expect(root.findButtons("cleanlocal")).toHaveLength(0);
    expect(root.textContent).toContain("Edited copy of eslint-no-console. Stays on this computer until .rerail holds rule settings.");

    // Turned-off local rule asks the user to turn it on before moving.
    ui.panel = { kind: "rule", id: "local:off" };
    renderPanel(root);
    expect(root.findButtons("movetorepo")).toHaveLength(0);
    expect(root.textContent).toContain("Turn this rule on before moving it to .rerail/rules — repo files run for everyone.");
  });

  it("renders Remove local copy for a repo rule with hasLocalFallback and switches to Remove anyway when waiting for merge or diverged", () => {
    const root = installDom();
    setScope({ repository: "repo-1", checkout: "/work/storefront" });
    data.repository = { setUp: true, repositoryKey: "repo-1", name: "storefront" };
    data.loaded = true;
    data.packs = [{ id: "worktree", name: "Custom rules", publisher: "worktree", category: "repository", rules: [] }];
    const wtSource = { kind: "pack", id: "worktree", packId: "worktree" };
    data.rules = new Map([
      ["local:with-fallback", ruleEntry("local:with-fallback", {
        origin: "pack",
        source: wtSource,
        folderStates: [{ folder: "", on: true, mode: "steer", suppressions: "honour", suppressionsSource: { by: "rule-default" }, source: wtSource }],
        hasLocalFallback: true,
      })],
      ["local:clean-repo", ruleEntry("local:clean-repo", {
        origin: "pack",
        source: wtSource,
        folderStates: [{ folder: "", on: true, mode: "steer", suppressions: "honour", suppressionsSource: { by: "rule-default" }, source: wtSource }],
        hasLocalFallback: false,
      })],
    ]);

    ui.panel = { kind: "rule", id: "local:with-fallback" };
    showTab("how");
    renderPanel(root);
    expect(root.findButtons("movetorepo")).toHaveLength(0);
    expect(root.findButtons("cleanlocal").map(b => b.textContent)).toEqual(["Remove local copy"]);

    // Waiting for merge shows Cancel + Remove anyway with git fetch hint.
    sheetState.cleanWait = { ruleId: "local:with-fallback", defaultBranch: "refs/remotes/origin/main", reason: "Not on origin/main" };
    renderPanel(root);
    expect(root.findButtons("cleanlocal")).toHaveLength(0);
    expect(root.findButtons("cleancancel").map(b => b.textContent)).toEqual(["Cancel"]);
    expect(root.findButtons("cleanlocalforce").map(b => b.textContent)).toEqual(["Remove anyway"]);
    expect(root.textContent).toContain("Not on origin/main yet. Commit, merge, and run git fetch first, or remove your local copy now.");

    // Diverged default-branch copy explains the difference.
    sheetState.cleanWait = { ruleId: "local:with-fallback", defaultBranch: "refs/remotes/origin/main", reason: "Diverged", diverged: true };
    renderPanel(root);
    expect(root.textContent).toContain("The file on origin/main differs from your local copy. Review the difference, or remove your local copy anyway.");

    // Repo rule without fallback shows neither button.
    ui.panel = { kind: "rule", id: "local:clean-repo" };
    renderPanel(root);
    expect(root.findButtons("movetorepo")).toHaveLength(0);
    expect(root.findButtons("cleanlocal")).toHaveLength(0);
    expect(root.findButtons("cleanlocalforce")).toHaveLength(0);
  });

  it("renders the Move all to repo banner on Custom rules only when 2+ movable local rules exist in a checkout scope", () => {
    const root = installDom();
    data.repository = { setUp: true, repositoryKey: "repo-1", name: "storefront" };
    data.checkoutBranch = "main";
    data.loaded = true;
    data.rulesAnswered = true;
    data.packsAnswered = true;
    ui.view = "created";

    // With 2 movable local rules + 1 edited copy in a checkout scope: banner appears for the 2 movable rules.
    setScope({ repository: "repo-1", checkout: "/work/storefront" });
    data.rules = new Map([
      ["local:one", ruleEntry("local:one")],
      ["local:two", ruleEntry("local:two")],
      ["local:copy", ruleEntry("local:copy", { copiedFromRuleId: "eslint-no-console" })],
    ]);
    renderPack(root);
    expect(root.findButtons("moveall").map(b => b.textContent)).toEqual(["Move all to repo"]);
    expect(root.textContent).toContain("2 rules are still kept on this computer.");
    expect(root.textContent).toContain("Move them into .rerail/rules in storefront (main) to share them through Git.");

    // With only 1 movable local rule: banner does not appear.
    data.rules = new Map([
      ["local:one", ruleEntry("local:one")],
      ["local:off", ruleEntry("local:off", { enabled: false })],
    ]);
    renderPack(root);
    expect(root.findButtons("moveall")).toHaveLength(0);

    // With 2 movable local rules but repository-only scope (no checkout): banner does not appear.
    ui.scope = { repository: "repo-1", checkout: null };
    data.rules = new Map([
      ["local:one", ruleEntry("local:one")],
      ["local:two", ruleEntry("local:two")],
    ]);
    renderPack(root);
    expect(root.findButtons("moveall")).toHaveLength(0);
  });
});
