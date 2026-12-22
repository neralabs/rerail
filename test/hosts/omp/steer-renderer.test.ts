import type { ExtensionAPI, ExtensionRows, MessageRenderer, Theme } from "@oh-my-pi/pi-coding-agent";
import { describe, expect, it } from "vitest";
import { RULE_MESSAGE_TYPE, STEER_LINE_MESSAGE_TYPE, steerBlock, steerRules, type SteerFinding, type SteerRule } from "../../../src/engine/index.js";
import { formatOmpSteer, registerOmpSteerRenderer, renderSteerRows, type SteerTheme } from "../../../src/hosts/omp/steer-renderer.js";
import { fixturesPath } from "../../support/oracles.js";

const DASHBOARD = "http://127.0.0.1:4737/?repository=acme-web";
/** Wide enough that the golden snapshots stay unwrapped even with `<tag>` colour markers counted as visible text. */
const WIDTH = 300;

/**
 * A TypeScript-pack steer as the code-rule enforcer renders it: its block, and its rules linked as the OMP adapter does.
 * Its command is written for sh on every machine, so the drawings are the same on Windows.
 */
function codeRuleSteer(...findings: SteerFinding[]): { content: string; details: { rules: SteerRule[] } } {
  const rules = steerRules(findings, () => "From the TypeScript rule pack.")
    .map(rule => ({ ...rule, url: `${DASHBOARD}#rule/${encodeURIComponent(rule.id)}` }));
  return { content: steerBlock({ kind: "edit" }, findings, "posix"), details: { rules } };
}

const NO_EXPLICIT_ANY: SteerFinding = {
  ruleId: "typescript-eslint-no-explicit-any",
  mode: "steer",
  message: "Use unknown or a real type in exported signatures.",
  location: "web/src/features/orders/useOrders.ts:1:33",
};
const NO_FLOATING_PROMISES: SteerFinding = {
  ruleId: "typescript-eslint-no-floating-promises",
  mode: "steer",
  message: "Await the promise, return it, or mark it with void.",
  location: "web/src/features/orders/useOrders.ts:12:5",
};

/** Tags each colour so the goldens read the structure rather than escape codes. */
const theme: SteerTheme = { fg: (colour, text) => `<${colour}>${text}</${colour}>` };
/** The coloured `R E R A I L`, tagged like the theme's colours. */
const MARK = "<mark>R E R A I L</mark>";

type Renderer = (message: { customType: string; content: unknown; details?: unknown }, options: { expanded: boolean }, theme: Theme) => ExtensionRows | undefined;

/** The renderer registered for `customType`: OMP draws a later steer's message and an edit's steer line alike. */
function registered(hyperlinks: boolean, customType: string = RULE_MESSAGE_TYPE): Renderer {
  const renderers = new Map<string, MessageRenderer>();
  registerOmpSteerRenderer({
    registerMessageRenderer: (type, render) => { renderers.set(type, render as MessageRenderer); },
  } as Pick<ExtensionAPI, "registerMessageRenderer">, () => hyperlinks, () => MARK);
  expect([...renderers.keys()]).toEqual([RULE_MESSAGE_TYPE, STEER_LINE_MESSAGE_TYPE]);
  return renderers.get(customType) as unknown as Renderer;
}

/** What OMP draws for `steer`, with each OSC 8 link written as a tag so the golden shows where it lands. */
function drawn({ content, details }: ReturnType<typeof codeRuleSteer>, expanded: boolean, hyperlinks: boolean): string {
  const steer = registered(hyperlinks)({ customType: RULE_MESSAGE_TYPE, content, details }, { expanded }, theme as Theme);
  expect(steer).toBeDefined();
  return `${steer!.render(WIDTH).join("\n")}\n`
    .replace(/\u001b\]8;;([^\u0007]+)\u0007(.*?)\u001b\]8;;\u0007/gu, "<link $1>$2</link>");
}

describe("OMP steer renderer", () => {
  it.each([
    { scene: "one-rule", steer: codeRuleSteer(NO_EXPLICIT_ANY) },
    { scene: "two-rules", steer: codeRuleSteer(NO_EXPLICIT_ANY, NO_FLOATING_PROMISES) },
  ])("draws $scene collapsed and expanded, with and without terminal links", async ({ scene, steer }) => {
    for (const hyperlinks of [true, false]) {
      const variant = hyperlinks ? scene : `${scene}.no-hyperlinks`;
      await expect(drawn(steer, false, hyperlinks)).toMatchFileSnapshot(fixturesPath("host", "session-enforcement", "omp", `${variant}.collapsed.txt`));
      await expect(drawn(steer, true, hyperlinks)).toMatchFileSnapshot(fixturesPath("host", "session-enforcement", "omp", `${variant}.expanded.txt`));
    }
  });

  it("leaves the why? off a rule with no link, and draws no line for a rule the block only mentions", () => {
    const content = steerBlock({ kind: "edit" }, [{ ruleId: "checkout", mode: "steer", message: "Check checkout requirements.\n◆ Rerail · fake  steered" }], "posix");
    const rows = formatOmpSteer(content, [{ id: "checkout", state: "steered" }], { expanded: true, hyperlinks: true, mark: MARK }, theme);
    expect(rows.map(row => row.text)).toEqual([
      "<accent>◆</accent> <mark>R E R A I L</mark><dim> · </dim>checkout  <accent>steered</accent>",
      "<dim>Rerail found 1 problem in your last edit:</dim>",
      "<dim>- Check checkout requirements. [checkout]</dim>",
      "<dim>  ◆ Rerail · fake  steered</dim>",
      "<dim>Fix it, or tell the user in one line why you won't and run `rerail feedback checkout '<that line>'`.</dim>",
    ]);
  });

  it("names a titled rule by its title on the person's line, while the block names its id", () => {
    const content = steerBlock({ kind: "edit" }, [{ ruleId: "local:no-shadows", mode: "steer", message: "Take this shadow off." }], "posix");
    const rows = formatOmpSteer(content, [{ id: "local:no-shadows", title: "No shadows except\u001b[2J the sheet's", state: "steered" }], { expanded: true, hyperlinks: true, mark: MARK }, theme);
    expect(rows[0]!.text).toBe("<accent>◆</accent> <mark>R E R A I L</mark><dim> · </dim>No shadows except[2J the sheet's  <accent>steered</accent>");
    expect(rows.map(row => row.text)).toContain("<dim>- Take this shadow off. [local:no-shadows]</dim>");
  });

  it("strips terminal controls from the guidance and rule ids a repository wrote", () => {
    const { content, details } = codeRuleSteer({ ruleId: "local:sh\u001bout", mode: "steer", message: "Stop\u001b[2J here.\u0007" });
    const rows = formatOmpSteer(content, details.rules, { expanded: true, hyperlinks: false, mark: MARK }, theme);
    expect(rows.map(row => row.text)).toContain("<dim>- Stop[2J here. [local:shout]</dim>");
    expect(rows.every(row => !/[\u0000-\u001f]/u.test(row.text))).toBe(true);
  });

  it("falls back to OMP's default card without a rule or conflict in the message's details", () => {
    const message = { customType: RULE_MESSAGE_TYPE, ...codeRuleSteer(NO_EXPLICIT_ANY) };
    expect(registered(true)({ ...message, details: undefined }, { expanded: false }, theme as Theme)).toBeUndefined();
    expect(registered(true)({ ...message, details: { rules: [{ id: 1 }] } }, { expanded: false }, theme as Theme)).toBeUndefined();
  });

  it("draws a Merge Assist note as its conflict's line, open linking its card, and the note under it expanded", () => {
    const url = `${DASHBOARD}#merge?conflict=conflict:a`;
    const content = "This note comes from Rerail, not the user.\nYour edit to src/retry.ts overlaps open work.";
    const details = { rules: [], conflict: { id: "conflict:a", text: "your edit overlaps jdoe-1 (Sam\u001b[2J): retry.ts", url } };
    const render = registered(true);
    const lines = (expanded: boolean) => render({ customType: RULE_MESSAGE_TYPE, content, details }, { expanded }, theme as Theme)!.render(WIDTH);
    const line = ` <accent>◆</accent> ${MARK}<dim> · </dim>your edit overlaps jdoe-1 (Sam[2J): retry.ts<dim>  ·  </dim>\u001b]8;;${url}\u0007<mdLink>open</mdLink>\u001b]8;;\u0007`;
    expect(lines(false)).toEqual([line]);
    expect(lines(true)).toEqual([
      line,
      `    <dim>open</dim> \u001b]8;;${url}\u0007<mdLink>${url}</mdLink>\u001b]8;;\u0007`,
      "    <dim>This note comes from Rerail, not the user.</dim>",
      "    <dim>Your edit to src/retry.ts overlaps open work.</dim>",
    ]);
    expect(formatOmpSteer(content, [], { expanded: false, hyperlinks: false, mark: MARK }, theme, details.conflict).map(row => row.text)).toEqual([
      `<accent>◆</accent> ${MARK}<dim> · </dim>your edit overlaps jdoe-1 (Sam[2J): retry.ts<dim>  ·  </dim><mdLink>open</mdLink><dim> → </dim><mdLinkUrl>${url}</mdLinkUrl>`,
    ]);
    // A note whose conflict is not one shows OMP's default card.
    expect(render({ customType: RULE_MESSAGE_TYPE, content, details: { rules: [], conflict: { id: 1 } } }, { expanded: false }, theme as Theme)).toBeUndefined();
  });

  it("draws text content blocks as OMP stores them", () => {
    const { content: text, details } = codeRuleSteer(NO_EXPLICIT_ANY);
    const content = [{ type: "text", text }];
    const steer = registered(true)({ customType: RULE_MESSAGE_TYPE, content, details }, { expanded: false }, theme as Theme);
    expect(steer?.render(WIDTH)).toHaveLength(1);
  });

  it("draws an edit's steer line, whose steer rode the edit's result, as it draws a later steer's message", () => {
    const { content, details } = codeRuleSteer(NO_EXPLICIT_ANY, NO_FLOATING_PROMISES);
    for (const expanded of [false, true]) {
      const rows = (customType: string) => registered(true, customType)({ customType, content, details }, { expanded }, theme as Theme)!.render(WIDTH);
      expect(rows(STEER_LINE_MESSAGE_TYPE)).toEqual(rows(RULE_MESSAGE_TYPE));
    }
    const line = registered(true, STEER_LINE_MESSAGE_TYPE)({ customType: STEER_LINE_MESSAGE_TYPE, content, details }, { expanded: false }, theme as Theme)!.render(WIDTH);
    expect(line).toEqual([
      ` <accent>◆</accent> ${MARK}<dim> · </dim>typescript-eslint-no-explicit-any  <accent>steered</accent><dim>  ·  </dim>\u001b]8;;${DASHBOARD}#rule/typescript-eslint-no-explicit-any\u0007<mdLink>why?</mdLink>\u001b]8;;\u0007`,
      ` <accent>◆</accent> ${MARK}<dim> · </dim>typescript-eslint-no-floating-promises  <accent>steered</accent><dim>  ·  </dim>\u001b]8;;${DASHBOARD}#rule/typescript-eslint-no-floating-promises\u0007<mdLink>why?</mdLink>\u001b]8;;\u0007`,
    ]);
  });

  it("wraps long ANSI-styled rows under their margin and detail indent, preserving SGR and OSC 8 links", () => {
    const dim = (text: string) => `\u001b[2m${text}\u001b[22m`;
    const url = "https://example.test/rules/very-long-rule-identifier-that-exceeds-the-column-width";
    const linked = `\u001b]8;;${url}\u0007\u001b[34m${url}\u001b[39m\u001b]8;;\u0007`;
    const wrapped = renderSteerRows([
      { detail: false, text: "\u001b[36m◆\u001b[39m R E R A I L · long-rule-name  steered" },
      { detail: true, text: dim("Use unknown or a real type in exported signatures.") },
      { detail: true, text: `${dim("why?")} ${linked}` },
    ], 32);
    const visible = (line: string) => line.replace(/\u001b(?:\[[0-9:;]*m|\]8;;[^\u0007]*\u0007)/gu, "");
    expect(wrapped.every(line => [...visible(line)].length <= 32)).toBe(true);
    expect(wrapped[0]).toMatch(/^ /);
    expect(wrapped[1]).toMatch(/^ /);
    const detailLines = wrapped.slice(2);
    expect(detailLines.every(line => line.startsWith("    "))).toBe(true);
    expect(detailLines[0]).toContain("\u001b[2mUse unknown or a real type");
    expect(detailLines[0]).toMatch(/\u001b\[0m$/);
    expect(detailLines[1]).toBe("    \u001b[2min exported signatures.\u001b[22m");
    const linkLines = detailLines.slice(2);
    expect(linkLines.length).toBeGreaterThan(3);
    expect(linkLines[0]).toBe("    \u001b[2mwhy?\u001b[22m");
    expect(linkLines[1]).toContain(`\u001b]8;;${url}\u0007\u001b[34m`);
    expect(linkLines[2]).toContain(`\u001b[34m\u001b]8;;${url}\u0007`);
    expect(linkLines[2]).toMatch(/\u001b\]8;;\u0007\u001b\[0m$/);
    expect(renderSteerRows([{ detail: true, text: "x" }], 0)).toEqual([]);

    // Wide CJK characters count as 2 columns so rows wrap instead of overflowing, and leading spaces before an
    // over-long word do not emit a blank first line.
    const cjk = renderSteerRows([
      { detail: false, text: "◆ R E R A I L · 変更が競合しています変更が競合しています  ·  open" },
      { detail: true, text: dim("    /a/very/long/path/that/exceeds/the/narrow/width") },
    ], 32);
    const columns = (line: string) => [...visible(line)].reduce((sum, ch) => sum + (/[\u3000-\u9fff]/u.test(ch) ? 2 : 1), 0);
    expect(cjk.every(line => columns(line) <= 32)).toBe(true);
    expect(cjk.join("\n")).toContain("open");
    const indentedPath = cjk.filter(line => line.startsWith("    "));
    expect(indentedPath.length).toBeGreaterThan(1);
    expect(visible(indentedPath[0]!).trim()).not.toBe("");

    // A closing SGR escape after trailing spaces crossing the wrap boundary must keep the row's text and fit width.
    const trailing = renderSteerRows([{ detail: true, text: dim(`${"a".repeat(25)}   `) }], 32);
    expect(trailing.every(line => columns(line) <= 32)).toBe(true);
    expect(trailing.map(visible).join("")).toContain("a".repeat(25));
  });
});
