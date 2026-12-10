import { afterEach, describe, expect, it, vi } from "vitest";
import { changeScope, refresh, setNeeds } from "../../../ui/poll.js";
import { data, editIsCopy, hasPendingPackDefinitions, packDefinitionPending, setScope, ui } from "../../../ui/state.js";
import { render as renderCatalog } from "../../../ui/views/packs.js";
import { render as renderPackPage } from "../../../ui/views/pack.js";
import { renderPackPanel } from "../../../ui/render/pack-panel.js";
import { renderPanel } from "../../../ui/render/panel.js";
import { sheetState } from "../../../ui/render/rule-sheet-actions.js";
import { renderSidenav } from "../../../ui/frame/sidenav.js";

class DomNode {
  tag: string;
  className = "";
  hidden = false;
  value = "";
  placeholder = "";
  oninput: (() => void) | null = null;
  dataset: Record<string, string> = {};
  children: DomNode[] = [];
  parentNode: DomNode | null = null;
  #text = "";
  readonly #attrs = new Map<string, string>();
  readonly #classes = new Set<string>();
  classList = {
    contains: (c: string) => this.#classes.has(c),
    toggle: (c: string, force?: boolean) => {
      const next = force === undefined ? !this.#classes.has(c) : force;
      if (next) this.#classes.add(c); else this.#classes.delete(c);
      return next;
    },
  };
  constructor(tag = "div", text = "") { this.tag = tag; this.#text = text; }
  get firstChild(): DomNode | null { return this.children[0] ?? null; }
  get lastChild(): DomNode | null { return this.children.at(-1) ?? null; }
  get nextSibling(): DomNode | null {
    if (this.parentNode === null) return null;
    const index = this.parentNode.children.indexOf(this);
    return index === -1 ? null : (this.parentNode.children[index + 1] ?? null);
  }
  remove(): void {
    if (this.parentNode === null) return;
    const index = this.parentNode.children.indexOf(this);
    if (index !== -1) this.parentNode.children.splice(index, 1);
    this.parentNode = null;
  }
  before(node: DomNode): void {
    if (this.parentNode === null) return;
    node.remove();
    const index = this.parentNode.children.indexOf(this);
    if (index !== -1) {
      this.parentNode.children.splice(index, 0, node);
      node.parentNode = this.parentNode;
    }
  }
  get textContent(): string {
    if (this.hidden) return "";
    return this.children.length ? this.children.map(c => c.textContent).join("") : this.#text;
  }
  set textContent(v: string) { this.#text = v; this.children = []; }
  append(...nodes: Array<DomNode | string>): void {
    for (const item of nodes) {
      const node = typeof item === "string" ? new DomNode("#text", item) : item;
      node.parentNode = this;
      this.children.push(node);
    }
  }
  replaceChildren(...nodes: Array<DomNode | string>): void {
    for (const c of this.children) c.parentNode = null;
    this.children = [];
    this.append(...nodes);
  }
  getAttribute(k: string): string | null { return this.#attrs.get(k) ?? null; }
  hasAttribute(k: string): boolean { return this.#attrs.has(k); }
  setAttribute(k: string, v: string): void {
    this.#attrs.set(k, v);
    if (k.startsWith("data-")) this.dataset[k.slice(5)] = v;
  }
  removeAttribute(k: string): void {
    this.#attrs.delete(k);
    if (k.startsWith("data-")) delete this.dataset[k.slice(5)];
  }
  findAll(predicate: (node: DomNode) => boolean): DomNode[] {
    const out: DomNode[] = [];
    const walk = (node: DomNode): void => {
      if (node.hidden) return;
      if (predicate(node)) out.push(node);
      for (const child of node.children) walk(child);
    };
    walk(this);
    return out;
  }
}

function installDom(): DomNode {
  const body = new DomNode("body");
  vi.stubGlobal("Node", DomNode);
  vi.stubGlobal("document", {
    body,
    createElement: (tag: string) => new DomNode(tag),
    createElementNS: (_ns: string, tag: string) => new DomNode(tag),
    createTextNode: (text: string) => new DomNode("#text", text),
  });
  return new DomNode("div");
}

const tsPack = {
  id: "typescript",
  name: "TypeScript",
  category: "language",
  covers: "TypeScript rules.",
  publisher: "rerail",
  version: "0.2.2",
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
  };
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
  data.recommendations = null;
  data.publishedPacks = null;
  data.loaded = false;
  data.accessRequired = false;
  data.missing = false;
  ui.view = "overview";
  ui.pack = null;
  ui.catView = "cards";
  ui.panel = null;
  ui.askOpen = false;
  ui.askIntent = "ask";
  ui.filter = "all";
  ui.query = "";
  sheetState.ruleId = null;
  sheetState.agentEdit = false;
  sheetState.delConfirm = false;
});

describe("pending /api/repository/rules and /api/rule-packs replies (#1526)", () => {
  it("keeps pack links and the pack sheet open without offering Add pack or Start on while rules membership is pending", () => {
    const catalogRoot = installDom();
    const sheetRoot = new DomNode("div");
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
    ["initial load with /api/rule-packs held", "repo:checkout-initial", [], false],
    ["refresh after adding the first checkout rule while /api/rule-packs is held", "repo:checkout-refresh", [tsPack], true],
  ])("waits for pack definitions before showing Custom rules count or edit-is-copy for a checkout rule (%s)", (_label, ruleId, initialPacks, packsAnswered) => {
    const navRoot = installDom();
    const pageRoot = new DomNode("div");
    const panelRoot = new DomNode("div");
    setScope({ repository: "repo-1", checkout: "/work/repo" });
    data.repository = { setUp: true, repositoryKey: "repo-1", name: "storefront", state: "started" };
    data.loaded = packsAnswered;
    data.rulesAnswered = true;
    data.packs = initialPacks;
    data.packsAnswered = packsAnswered;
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
    expect(panelRoot.textContent).not.toContain("From a rule pack, added on its own");

    // Typing into the draft is preserved when /api/rule-packs arrives and fills in the hints.
    draft.value = "Updated draft message";
    data.packs = [...initialPacks, {
      ...worktreePack,
      rules: [{ id: ruleId, title: "Checkout rule", group: "Other", mode: "steer", on: true }],
    }];
    data.packsAnswered = true;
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
    expect(panelRoot.textContent).toContain("In the repo, in .rerail/rules");
    expect(panelRoot.textContent).toContain("Reaches open sessions once your agent saves it.");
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

  it("marks rulesAnswered and packsAnswered independently as each reply arrives and resets both on changeScope", async () => {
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
    const polling = refresh();

    await vi.waitFor(() => expect(pending.has("/api/rule-packs")).toBe(true));
    await vi.waitFor(() => expect(pending.has("/api/repository/rules")).toBe(true));
    expect(data.packsAnswered).toBe(false);
    expect(data.rulesAnswered).toBe(false);

    pending.get("/api/rule-packs")!({ packs: [tsPack], skipped: [] });
    await vi.waitFor(() => expect(data.packsAnswered).toBe(true));
    expect(data.rulesAnswered).toBe(false);

    pending.get("/api/repository/rules")!({ rules: [], unavailable: [] });
    await polling;
    expect(data.rulesAnswered).toBe(true);

    // Switching scopes clears both flags and drops the previous scope's pack definitions.
    changeScope({ repository: "repo-2" });
    expect(data.rulesAnswered).toBe(false);
    expect(data.packsAnswered).toBe(false);
    expect(data.packs).toEqual([]);
  });
});
