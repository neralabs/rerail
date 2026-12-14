/**
 * Minimal DOM node stub for unit-testing `ui/` render modules under Node without jsdom.
 *
 * Assumptions and limits:
 * - Supports only the subset of DOM APIs that `ui/dom.js`, `ui/render/`, `ui/frame/`, and `ui/views/` call
 *   (`createElement`, `createElementNS`, `createTextNode`, `append`, `replaceChildren`, `before`, `remove`,
 *   attributes, `dataset`, `classList`, `hidden`, `value`, `placeholder`, `checked`, `oninput`, `contains`,
 *   `querySelectorAll` by tag name, and a `document.addEventListener` that ignores what it is given).
 * - `textContent` and `findAll` / `findButtons` skip nodes with `hidden === true` so assertions reflect visible output.
 * - Does not implement other CSS selectors, event bubbling, layout, or focus management; tests needing
 *   real browser DOM behaviour belong in `e2e/`.
 */
import { vi } from "vitest";

export class StubDomNode {
  tag: string;
  className = "";
  hidden = false;
  value = "";
  placeholder = "";
  checked = false;
  oninput: (() => void) | null = null;
  dataset: Record<string, string> = {};
  children: StubDomNode[] = [];
  parentNode: StubDomNode | null = null;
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

  constructor(tag = "div", text = "") {
    this.tag = tag;
    this.#text = text;
  }

  get firstChild(): StubDomNode | null { return this.children[0] ?? null; }
  get lastChild(): StubDomNode | null { return this.children.at(-1) ?? null; }
  get nextSibling(): StubDomNode | null {
    if (this.parentNode === null) return null;
    const index = this.parentNode.children.indexOf(this);
    return index === -1 ? null : (this.parentNode.children[index + 1] ?? null);
  }

  contains(node: StubDomNode | null | undefined): boolean {
    for (let at = node ?? null; at !== null; at = at.parentNode) if (at === this) return true;
    return false;
  }

  remove(): void {
    if (this.parentNode === null) return;
    const index = this.parentNode.children.indexOf(this);
    if (index !== -1) this.parentNode.children.splice(index, 1);
    this.parentNode = null;
  }

  before(node: StubDomNode): void {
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

  set textContent(v: string) {
    this.#text = v;
    this.children = [];
  }

  append(...nodes: Array<StubDomNode | string>): void {
    for (const item of nodes) {
      const node = typeof item === "string" ? new StubDomNode("#text", item) : item;
      node.parentNode = this;
      this.children.push(node);
    }
  }

  replaceChildren(...nodes: Array<StubDomNode | string>): void {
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

  findAll(predicate: (node: StubDomNode) => boolean): StubDomNode[] {
    const out: StubDomNode[] = [];
    const walk = (node: StubDomNode): void => {
      if (node.hidden) return;
      if (predicate(node)) out.push(node);
      for (const child of node.children) walk(child);
    };
    walk(this);
    return out;
  }

  /** Every element under this one with tag `tag`, hidden or not: all the page's filter menus ask for. */
  querySelectorAll(tag: string): StubDomNode[] {
    return this.children.flatMap(child => [...(child.tag === tag ? [child] : []), ...child.querySelectorAll(tag)]);
  }

  findButtons(act?: string): StubDomNode[] {
    return this.findAll(node => node.tag === "button" && (act === undefined || node.getAttribute("data-act") === act));
  }
}

/** Stubs global `Node` and `document` for UI render tests and returns a root container node. */
export function installDom(): StubDomNode {
  const body = new StubDomNode("body");
  vi.stubGlobal("Node", StubDomNode);
  vi.stubGlobal("document", {
    body,
    createElement: (tag: string) => new StubDomNode(tag),
    createElementNS: (_ns: string, tag: string) => new StubDomNode(tag),
    createTextNode: (text: string) => new StubDomNode("#text", text),
    // The page's filter menus close on a click or Esc anywhere, so the page listens on the document.
    addEventListener: () => {},
  });
  return new StubDomNode("div");
}
