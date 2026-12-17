import { afterEach, describe, expect, it, vi } from "vitest";
import { attachedPacksOf, changeScope, refresh, setNeeds } from "../../../ui/poll.js";
import { data, editIsCopy, hasPendingPackDefinitions, packDefinitionPending, setScope, ui } from "../../../ui/state.js";
import { historyOrigin } from "../../../ui/history-model.js";
import { render as renderCatalog } from "../../../ui/views/packs.js";
import { render as renderPackPage } from "../../../ui/views/pack.js";
import { renderPackPanel } from "../../../ui/render/pack-panel.js";
import { renderPanel } from "../../../ui/render/panel.js";
import { sheetState } from "../../../ui/render/rule-sheet-actions.js";
import { showTab } from "../../../ui/render/rule-control.js";
import { renderSidenav } from "../../../ui/frame/sidenav.js";
import { clearCriteria, languagesOf } from "../../../ui/models/rule-search.js";
import { installDom, StubDomNode } from "../support/dom-stub.js";

const tsPack = {
  id: "typescript",
  name: "TypeScript",
  category: "language",
  covers: "TypeScript rules.",
  publisher: "rerail",
  version: "0.2.2",
  languages: ["typescript"],
  rules: [
    { id: "ts:no-any", title: "No any", group: "Types", mode: "steer", on: true },
    { id: "ts:opt-in", title: "Opt-in rule", group: "Types", mode: "log", on: false },
  ],
};

const worktreePack = {
  id: "worktree",
  name: "This repository's own rules",
  category: "repository",
  covers: "Checkout rules.",
  publisher: "worktree",
  languages: [],
  rules: [{ id: "repo:checkout-one", title: "Checkout rule", group: "Other", mode: "steer", on: true }],
};

function storedRule(id: string, sourceKind: "library_rule" | "pack", sourceId: string) {
  const source = { kind: sourceKind, id: sourceId, packId: sourceKind === "pack" ? sourceId : null };
  return {
    kind: "file",
    rule: {
      id,
      title: `Title of ${id}`,
      description: `Description of ${id}.`,
      mode: "steer",
      clauses: [{ violation: { message: `Fix ${id}` } }],
    },
    enabled: true,
    origin: sourceKind === "library_rule" ? "user" : "pack",
    source,
    folders: [""],
    folderStates: [{ folder: "", on: true, mode: "steer", suppressions: "honour", suppressionsSource: { by: "rule-default" }, source }],
    mixed: false,
    addedAt: 1_700_000_000_000,
    updatedAt: null,
    copiedFromRuleId: null,
    hasLocalFallback: false,
    configError: null,
    inactive: null,
    languages: ["typescript"],
  };
}

const freshPack = {
  id: "fresh-pack",
  name: "Fresh pack",
  category: "framework",
  covers: "A pack added while the page is open.",
  publisher: "rerail",
  version: "0.1.0",
  rules: [{ id: "fresh:rule", title: "Fresh rule", group: "Other", mode: "steer", on: true }],
};

/** A TypeScript rule of the pack `packId`, which the language pages list. */
function typescriptRule(id: string, packId: string) {
  const stored = storedRule(id, "pack", packId);
  return { ...stored, rule: { ...stored.rule, language: "typescript" } };
}

/**
 * The repository after Fresh pack was added while a page is open: its rule is in, but the packs read that has its
 * definition is still in flight.
 */
function pendingFreshPack() {
  setScope({ repository: "repo-1", checkout: "/work/repo" });
  data.repository = { setUp: true, repositoryKey: "repo-1", name: "storefront", state: "started" };
  data.packs = [tsPack];
  data.attachedPacks = new Map([["typescript", [""]], ["fresh-pack", [""]]]);
  data.rules = new Map([
    ["ts:no-any", typescriptRule("ts:no-any", "typescript")],
    ["fresh:rule", typescriptRule("fresh:rule", "fresh-pack")],
  ]);
  data.rulesAnswered = true;
  data.packsAnswered = true;
  data.packsPending = true;
  data.loaded = true;
  ui.language = languagesOf(data.rules.get("ts:no-any")!)[0]!;
  expect(packDefinitionPending(data.rules.get("fresh:rule")!)).toBe(true);
}

afterEach(() => {
  vi.unstubAllGlobals();
  setScope(null);
  data.repository = null;
  data.checkout = null;
  data.checkoutBranch = null;
  data.rules = new Map();
  data.attachedPacks = new Map();
  data.rulesAnswered = false;
  data.packs = [];
  data.packsSkipped = [];
  data.packsAnswered = false;
  data.packsPending = false;
  data.missingPacks = new Set();
  data.recommendations = null;
  data.publishedPacks = null;
  data.loaded = false;
  data.accessRequired = false;
  data.missing = false;
  ui.view = "overview";
  ui.pack = null;
  ui.language = null;
  ui.catView = "cards";
  ui.panel = null;
  ui.askOpen = false;
  ui.askIntent = "ask";
  clearCriteria();
  ui.query = "";
  sheetState.ruleId = null;
  sheetState.agentEdit = false;
  sheetState.delConfirm = false;
});

describe("pending /api/repository/rules and /api/rule-packs replies (#1526)", () => {
  it("keeps pack links and the pack sheet open without offering Add pack or Start on while rules membership is pending", () => {
    const catalogRoot = installDom();
    const sheetRoot = new StubDomNode("div");
    setScope({ repository: "repo-1", checkout: "/work/repo" });
    data.repository = { setUp: true, repositoryKey: "repo-1", name: "storefront", state: "started" };
    data.packs = [tsPack];
    data.packsAnswered = true;
    data.rulesAnswered = false;
    data.recommendations = [{ packId: "typescript" }, { packId: "python" }];
    ui.view = "packs";

    for (const catView of ["cards", "list"] as const) {
      ui.catView = catView;
      renderCatalog(catalogRoot);
      expect(catalogRoot.findAll(n => n.getAttribute("data-act") === "viewpack" && n.getAttribute("data-i") === "typescript")).toHaveLength(1);
      expect(catalogRoot.textContent).not.toContain("Add pack");
      expect(catalogRoot.textContent).not.toContain("Remove pack");
      expect(catalogRoot.textContent).not.toContain("0 of");
    }

    renderPackPanel(sheetRoot, tsPack);
    expect(sheetRoot.textContent).toContain("TypeScript");
    expect(sheetRoot.textContent).toContain("No any");
    expect(sheetRoot.textContent).not.toContain("Add pack");
    expect(sheetRoot.textContent).not.toContain("Remove pack");
    expect(sheetRoot.textContent).not.toContain("On as soon as the pack is added.");
    expect(sheetRoot.textContent).not.toContain("Adding it gives its rules");

    // Once /api/repository/rules answers with TypeScript attached, both surfaces switch to Added / Remove pack.
    data.attachedPacks = new Map([["typescript", [""]]]);
    data.rules = new Map([["ts:no-any", storedRule("ts:no-any", "pack", "typescript")]]);
    data.rulesAnswered = true;

    renderCatalog(catalogRoot);
    expect(catalogRoot.textContent).toContain("1 of 1 added");
    expect(catalogRoot.textContent).toContain("Added");
    expect(catalogRoot.textContent).toContain("Remove pack");
    expect(catalogRoot.textContent).not.toContain("Add pack");

    renderPackPanel(sheetRoot, tsPack);
    expect(sheetRoot.textContent).toContain("2 rules · added");
    expect(sheetRoot.textContent).toContain("Remove pack");
    expect(sheetRoot.textContent).not.toContain("Add pack");
    expect(sheetRoot.textContent).not.toContain("On as soon as the pack is added.");

    // For an unattached pack once rules have answered, Add pack and Start on appear as expected.
    data.attachedPacks = new Map();
    data.rules = new Map();
    renderPackPanel(sheetRoot, tsPack);
    expect(sheetRoot.textContent).toContain("Add pack");
    expect(sheetRoot.textContent).toContain("On as soon as the pack is added.");
  });

  it("does not label an installed pack as Not installed or show its install command before /api/rule-packs answers", () => {
    const catalogRoot = installDom();
    setScope({ repository: "repo-1", checkout: "/work/repo" });
    data.repository = { setUp: true, repositoryKey: "repo-1", name: "storefront", state: "started" };
    data.packs = [];
    data.packsAnswered = false;
    data.publishedPacks = {
      packs: [
        {
          id: "typescript", name: "TypeScript", category: "language", covers: "TypeScript rules.",
          publisher: "rerail", packageName: "@neralabs/rerail-pack-typescript", version: "0.2.2",
          ruleCount: 2, installedVersion: "0.2.2",
        },
        {
          id: "django", name: "Django", category: "framework", covers: "Django rules.",
          publisher: "rerail", packageName: "@neralabs/rerail-pack-django", version: "0.2.0",
          ruleCount: 25, installedVersion: null,
        },
      ],
      unread: null,
    };
    ui.view = "packs";

    for (const catView of ["cards", "list"] as const) {
      ui.catView = catView;
      renderCatalog(catalogRoot);
      expect(catalogRoot.textContent).toContain("Loading rule packs…");
      expect(catalogRoot.textContent).not.toContain("Not installed");
      expect(catalogRoot.textContent).not.toContain("rerail packs add typescript@0.2.2");
    }

    // Releasing /api/rule-packs renders TypeScript as installed and Django as Not installed.
    data.packs = [tsPack];
    data.packsAnswered = true;
    data.rulesAnswered = true;
    renderCatalog(catalogRoot);
    expect(catalogRoot.textContent).not.toContain("Loading rule packs…");
    expect(catalogRoot.textContent).not.toContain("rerail packs add typescript@0.2.2");
    expect(catalogRoot.textContent).toContain("TypeScript");
    expect(catalogRoot.textContent).toContain("rerail packs add django@0.2.0");
  });

  it.each([
    ["initial load with /api/rule-packs held", "repo:checkout-initial", [], false, false],
    ["refresh after adding the first checkout rule while /api/rule-packs is in flight", "repo:checkout-refresh", [tsPack], true, true],
  ])("waits for pack definitions before showing Custom rules count or edit-is-copy for a checkout rule (%s)", (_label, ruleId, initialPacks, packsAnswered, packsPending) => {
    const navRoot = installDom();
    const pageRoot = new StubDomNode("div");
    const panelRoot = new StubDomNode("div");
    setScope({ repository: "repo-1", checkout: "/work/repo" });
    data.repository = { setUp: true, repositoryKey: "repo-1", name: "storefront", state: "started" };
    data.loaded = packsAnswered;
    data.rulesAnswered = true;
    data.packs = initialPacks;
    data.packsAnswered = packsAnswered;
    data.packsPending = packsPending;
    const checkoutRule = storedRule(ruleId, "pack", "worktree");
    data.rules = new Map([
      ["local:one", storedRule("local:one", "library_rule", "local:one")],
      ["local:two", storedRule("local:two", "library_rule", "local:two")],
      [ruleId, checkoutRule],
    ]);
    data.attachedPacks = new Map([["worktree", [""]]]);

    expect(packDefinitionPending(checkoutRule)).toBe(true);
    expect(hasPendingPackDefinitions()).toBe(true);
    expect(editIsCopy(checkoutRule)).toBeNull();

    // Sidebar keeps the Custom rules link available but omits the incomplete 2/2 count.
    renderSidenav(navRoot);
    const customLink = navRoot.findAll(n => n.getAttribute("data-i") === "created");
    expect(customLink).toHaveLength(1);
    expect(customLink[0]!.textContent).toBe("Custom rules");
    expect(customLink[0]!.textContent).not.toContain("2/2");

    // Custom rules page waits instead of showing an incomplete 2-rule page.
    ui.view = "created";
    renderPackPage(pageRoot);
    expect(pageRoot.textContent).toContain("Loading…");

    // Rule sheet keeps the What the agent sees editor open and available without claiming it makes a copy.
    ui.view = "overview";
    ui.panel = { kind: "rule", id: ruleId };
    sheetState.ruleId = ruleId;
    sheetState.agentEdit = true;
    ui.askOpen = true;
    ui.askIntent = "check";
    renderPanel(panelRoot);

    const draft = panelRoot.findAll(n => n.getAttribute("id") === "agentDraft")[0]!;
    expect(draft).toBeDefined();
    expect(draft.value).toBe(`Fix ${ruleId}`);
    expect(panelRoot.textContent).not.toContain("Added to Custom rules as your edited copy.");
    showTab("how");
    renderPanel(panelRoot);
    expect(panelRoot.textContent).not.toContain("From a rule pack, added on its own");
    showTab("one");
    renderPanel(panelRoot);

    // Typing into the draft is preserved when /api/rule-packs arrives and fills in the hints.
    draft.value = "Updated draft message";
    data.packs = [...initialPacks, {
      ...worktreePack,
      rules: [{ id: ruleId, title: "Checkout rule", group: "Other", mode: "steer", on: true }],
    }];
    data.packsAnswered = true;
    data.packsPending = false;
    data.loaded = true;

    expect(packDefinitionPending(checkoutRule)).toBe(false);
    expect(hasPendingPackDefinitions()).toBe(false);
    expect(editIsCopy(checkoutRule)).toBe(false);

    renderSidenav(navRoot);
    expect(navRoot.findAll(n => n.getAttribute("data-i") === "created")[0]!.textContent).toContain("3/3");

    ui.view = "created";
    renderPackPage(pageRoot);
    expect(pageRoot.textContent).toContain("3 steer");

    ui.view = "overview";
    renderPanel(panelRoot);
    expect(panelRoot.findAll(n => n.getAttribute("id") === "agentDraft")[0]!.value).toBe("Updated draft message");
    expect(panelRoot.textContent).toContain("Reaches open sessions once your agent saves it.");
    // Source is on How it works.
    showTab("how");
    renderPanel(panelRoot);
    expect(panelRoot.textContent).toContain("In the repo, in .rerail/rules");
    showTab("one");
    expect(panelRoot.textContent).not.toContain("Added to Custom rules as your edited copy.");
  });

  it("updates the open editor hint in place to the copy notice if /api/rule-packs resolves the rule as an installed pack", () => {
    const panelRoot = installDom();
    setScope({ repository: "repo-1", checkout: "/work/repo" });
    data.repository = { setUp: true, repositoryKey: "repo-1", name: "storefront", state: "started" };
    data.rulesAnswered = true;
    data.packs = [];
    data.packsAnswered = false;
    const rule = storedRule("ts:no-any", "pack", "typescript");
    data.rules = new Map([["ts:no-any", rule]]);

    ui.panel = { kind: "rule", id: "ts:no-any" };
    sheetState.ruleId = "ts:no-any";
    sheetState.agentEdit = true;
    renderPanel(panelRoot);

    const draft = panelRoot.findAll(n => n.getAttribute("id") === "agentDraft")[0]!;
    draft.value = "User edit in progress";
    expect(panelRoot.textContent).not.toContain("Added to Custom rules as your edited copy.");
    expect(panelRoot.textContent).not.toContain("Reaches open sessions once your agent saves it.");

    data.packs = [tsPack];
    data.packsAnswered = true;
    renderPanel(panelRoot);

    expect(panelRoot.findAll(n => n.getAttribute("id") === "agentDraft")[0]!.value).toBe("User edit in progress");
    expect(panelRoot.textContent).toContain("Added to Custom rules as your edited copy. This one turns off. Reaches open sessions once your agent saves it.");
  });

  it("shows 'No rule pack by that name.' for an attached unavailable pack, keeps Custom rules stable during later refreshes, and waits for a newly attached pack", () => {
    const pageRoot = installDom();
    const navRoot = new StubDomNode("div");
    const panelRoot = new StubDomNode("div");
    setScope({ repository: "repo-1", checkout: "/work/repo" });
    data.repository = { setUp: true, repositoryKey: "repo-1", name: "storefront", state: "started" };
    data.attachedPacks = attachedPacksOf([], [{ sourceKind: "pack", sourceId: "gone", folder: "" }]);
    data.packs = [tsPack];
    data.rulesAnswered = true;
    data.packsAnswered = true;
    data.packsPending = false;
    data.missingPacks = new Set(["gone"]);
    data.loaded = true;

    ui.view = "pack";
    ui.pack = "gone";
    renderPackPage(pageRoot);
    expect(pageRoot.textContent).toContain("No rule pack by that name.");
    expect(pageRoot.textContent).toContain("gone");
    expect(pageRoot.textContent).not.toContain("Loading…");

    // Once /api/rule-packs has settled, a pack rule whose pack is missing falls back rather than staying pending forever.
    const orphanRule = storedRule("gone:rule", "pack", "gone");
    data.rules = new Map([
      ["local:one", storedRule("local:one", "library_rule", "local:one")],
      ["gone:rule", orphanRule],
    ]);
    expect(packDefinitionPending(orphanRule)).toBe(false);
    expect(editIsCopy(orphanRule)).toBe(true);
    expect(historyOrigin("gone:rule")).toBe("From a rule pack");

    ui.panel = { kind: "rule", id: "gone:rule" };
    showTab("how");
    renderPanel(panelRoot);
    expect(panelRoot.textContent).toContain("From a rule pack, added on its own");
    showTab("one");

    // During a later refresh (packsPending = true), a pack already known missing does not blank Custom rules or its count.
    data.packsPending = true;
    expect(packDefinitionPending(orphanRule)).toBe(false);
    renderSidenav(navRoot);
    expect(navRoot.findAll(n => n.getAttribute("data-i") === "created")[0]!.textContent).toContain("1/1");
    ui.view = "created";
    renderPackPage(pageRoot);
    expect(pageRoot.textContent).toContain("1 steer");
    expect(pageRoot.textContent).not.toContain("Loading…");

    // A newly attached pack not yet in missingPacks still waits while packsPending is true.
    data.attachedPacks = new Map([["gone", [""]], ["fresh-pack", [""]]]);
    ui.view = "pack";
    ui.pack = "fresh-pack";
    renderPackPage(pageRoot);
    expect(pageRoot.textContent).toContain("Loading…");
  });

  it("keeps Search rules and a language's page on Loading… while a newly attached pack's definition is pending", () => {
    const pageRoot = installDom();
    pendingFreshPack();

    for (const view of ["search", "language"] as const) {
      ui.view = view;
      renderPackPage(pageRoot);
      expect(pageRoot.textContent).toContain("Loading…");
    }

    // Once /api/rule-packs answers with the new pack, both pages list its rule under it.
    data.packs = [tsPack, freshPack];
    data.packsPending = false;
    for (const view of ["search", "language"] as const) {
      ui.view = view;
      renderPackPage(pageRoot);
      expect(pageRoot.textContent).not.toContain("Loading…");
      expect(pageRoot.textContent).toContain("Fresh pack");
    }
  });

  it("leaves a rule whose pack definition is pending out of a language pack's other places, rather than counting it as Custom rules", () => {
    const pageRoot = installDom();
    pendingFreshPack();
    ui.view = "pack";
    ui.pack = "typescript";
    ui.query = "Title";

    renderPackPage(pageRoot);
    expect(pageRoot.textContent).not.toContain("Loading…");
    expect(pageRoot.textContent).not.toContain("Custom rules");
    expect(pageRoot.textContent).not.toContain("more rule affects");

    // Once /api/rule-packs answers, the rule is counted under its own pack.
    data.packs = [tsPack, freshPack];
    data.packsPending = false;
    renderPackPage(pageRoot);
    expect(pageRoot.textContent).toContain("1 more rule affects");
    expect(pageRoot.textContent).toContain("in another pack");
    expect(pageRoot.textContent).not.toContain("Custom rules");
  });

  it("tracks rulesAnswered, packsAnswered, packsPending, and missingPacks across initial and subsequent polls and resets on changeScope", async () => {
    vi.stubGlobal("location", { origin: "http://127.0.0.1:4000" });
    const pending = new Map<string, (body: unknown) => void>();
    vi.stubGlobal("fetch", (input: URL | string) => {
      const path = new URL(String(input)).pathname;
      const { promise, resolve } = Promise.withResolvers<Response>();
      const answer = (body: unknown) => resolve(new Response(JSON.stringify(body), { status: 200 }));
      if (path === "/api/repository/rules" || path === "/api/rule-packs") {
        pending.set(path, answer);
      } else if (path === "/api/repositories") {
        answer({ repositories: [] });
      } else if (path === "/healthz") {
        answer({ version: "0.2.6", pid: 1, experiments: [] });
      } else if (path === "/api/repository") {
        answer({ repository: { repositoryKey: "repo-1", name: "storefront", setUp: true, state: "started" }, checkout: null });
      }
      return promise;
    });

    setNeeds(() => ["rules", "packs"]);
    setScope({ repository: "repo-1" });
    const firstPoll = refresh();

    await vi.waitFor(() => expect(pending.has("/api/rule-packs")).toBe(true));
    await vi.waitFor(() => expect(pending.has("/api/repository/rules")).toBe(true));
    expect(data.packsAnswered).toBe(false);
    expect(data.packsPending).toBe(true);
    expect(data.rulesAnswered).toBe(false);

    pending.get("/api/rule-packs")!({ packs: [tsPack], skipped: [] });
    await vi.waitFor(() => expect(data.packsAnswered).toBe(true));
    expect(data.packsPending).toBe(false);
    expect(data.rulesAnswered).toBe(false);

    pending.get("/api/repository/rules")!({
      rules: [
        {
          kind: "file",
          rule: { id: "local:one", title: "Local", mode: "steer", clauses: [] },
          folder: "", on: true, mode: "steer", source: { kind: "library_rule", id: "local:one", packId: null },
          onSource: {}, modeSource: {}, suppressions: "honour", suppressionsSource: {}, config: null, configSource: {}, revision: 1,
        },
        {
          kind: "file",
          rule: { id: "gone:rule", title: "Orphan", mode: "steer", clauses: [] },
          folder: "", on: true, mode: "steer", source: { kind: "pack", id: "gone", packId: "gone" },
          onSource: {}, modeSource: {}, suppressions: "honour", suppressionsSource: {}, config: null, configSource: {}, revision: 1,
        },
      ],
      unavailable: [{ sourceKind: "pack", sourceId: "gone", folder: "" }],
    });
    await firstPoll;
    expect(data.rulesAnswered).toBe(true);
    // Even when /api/rule-packs settled before /api/repository/rules, missingPacks captures "gone".
    expect(data.missingPacks.has("gone")).toBe(true);

    // On the next refresh, packsPending is true while /api/rule-packs is in flight, without blanking Custom rules for "gone".
    pending.clear();
    const secondPoll = refresh();
    await vi.waitFor(() => expect(pending.has("/api/rule-packs")).toBe(true));
    await vi.waitFor(() => expect(pending.has("/api/repository/rules")).toBe(true));
    expect(data.packsAnswered).toBe(true);
    expect(data.packsPending).toBe(true);
    expect(packDefinitionPending(data.rules.get("gone:rule") as object)).toBe(false);
    expect(hasPendingPackDefinitions()).toBe(false);
    pending.get("/api/repository/rules")!({ rules: [], unavailable: [{ sourceKind: "pack", sourceId: "gone", folder: "" }] });
    pending.get("/api/rule-packs")!({ packs: [tsPack], skipped: [] });
    await secondPoll;
    expect(data.packsPending).toBe(false);
    expect(data.missingPacks.has("gone")).toBe(true);

    // Switching scopes clears all flags and drops the previous scope's pack definitions.
    changeScope({ repository: "repo-2" });
    expect(data.rulesAnswered).toBe(false);
    expect(data.packsAnswered).toBe(false);
    expect(data.packsPending).toBe(false);
    expect(data.missingPacks.size).toBe(0);
    expect(data.packs).toEqual([]);
  });
});
