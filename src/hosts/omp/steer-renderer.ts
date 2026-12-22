import type { ExtensionAPI, ExtensionRows, Theme } from "@oh-my-pi/pi-coding-agent";
import { isConflictNotice, isSteerRule, RULE_MESSAGE_TYPE, STEER_LINE_MESSAGE_TYPE, type ConflictNotice, type SteerRule } from "../../engine/adapter-contract.js";
import { STEER_GLYPHS, steerRuleName } from "../../engine/code-rule/rerail-steer.js";
import { colourDepth, rerailMark } from "../../presentation/rerail-mark.js";
import { terminalDrawsHyperlinks } from "../../presentation/terminal-hyperlinks.js";

/** The theme colours the steer is drawn with: OMP's own, so it reads as part of the host and not as a Rerail banner. */
export type SteerTheme = Pick<Theme, "fg">;

/** One row of the drawn steer. A detail row is padded by `DETAIL_INDENT`, so it wraps under its own indentation. */
export interface SteerRow {
  readonly detail: boolean;
  readonly text: string;
}

/** Expanded detail sits three columns in, under the rule id rather than under the glyph. */
const DETAIL_INDENT = 3;
/** The host's default card pads one column; the steer keeps that margin. */
const MARGIN = 1;

const CONTROL = /[\p{Cc}\p{Cf}\p{Zl}\p{Zp}]/gu;
/** Guidance and rule ids are repository text; nothing in them may move the cursor or open a link of its own. */
const terminalText = (value: string): string => value.replace(CONTROL, "");
/** BEL-terminated OSC 8, matching the host TUI's own link framing. */
const hyperlink = (url: string, text: string): string => `\u001b]8;;${terminalText(url)}\u0007${text}\u001b]8;;\u0007`;

/** The rules a steer message's details carry (`sendNativeDeliveries`, `steerLine`); none when they are missing or malformed. */
function detailRules(details: unknown): SteerRule[] {
  if (details === null || typeof details !== "object" || !("rules" in details) || !Array.isArray(details.rules)) return [];
  return details.rules.filter(isSteerRule);
}

/** The conflict a Merge Assist note's details carry (`sendNativeDeliveries`); none when it is missing or malformed. */
function detailConflict(details: unknown): ConflictNotice | undefined {
  if (details === null || typeof details !== "object" || !("conflict" in details)) return undefined;
  return isConflictNotice(details.conflict) ? details.conflict : undefined;
}

/**
 * `◆ R E R A I L · <rule>  steered`, `steerHeadlines`' header: the glyph and state in the theme's accent, the separator
 * dimmed, and Rerail as its mark, the footer's coloured letters.
 */
function headerText(rule: SteerRule, mark: string, theme: SteerTheme): string {
  return `${theme.fg("accent", STEER_GLYPHS[rule.state])} ${mark}${theme.fg("dim", " · ")}${terminalText(steerRuleName(rule))}  ${theme.fg("accent", rule.state)}`;
}

/** The `why?` (or `open`) after a headline: the word itself linked where the terminal draws links, else the word and its address. */
function linkText(word: string, url: string, hyperlinks: boolean, theme: SteerTheme): string {
  const separator = theme.fg("dim", "  ·  ");
  if (hyperlinks) return `${separator}${hyperlink(url, theme.fg("mdLink", word))}`;
  return `${separator}${theme.fg("mdLink", word)}${theme.fg("dim", " → ")}${theme.fg("mdLinkUrl", terminalText(url))}`;
}

/**
 * The person's line for the conflict a Merge Assist note surfaces, `◆ R E R A I L · your edit overlaps <label>
 * (<author>): <title>  ·  open` (`conflictLine`), `open` linking its card; expanded, its link written out under it.
 */
function conflictRows({ text, url }: ConflictNotice, options: { expanded: boolean; hyperlinks: boolean; mark: string }, theme: SteerTheme): SteerRow[] {
  const header = `${theme.fg("accent", STEER_GLYPHS.steered)} ${options.mark}${theme.fg("dim", " · ")}${terminalText(text)}`;
  const rows: SteerRow[] = [{ detail: false, text: `${header}${url === undefined ? "" : linkText("open", url, options.hyperlinks, theme)}` }];
  if (options.expanded && url !== undefined && options.hyperlinks) {
    rows.push({ detail: true, text: `${theme.fg("dim", "open")} ${hyperlink(url, theme.fg("mdLink", terminalText(url)))}` });
  }
  return rows;
}

/**
 * The steer as the person sees it in OMP (design D4): one line per rule, `◆ R E R A I L · <rule>  steered  ·  why?`, the
 * same line Claude Code and Codex show, built from the rules the message carries. Expanded (Ctrl+O) adds under each
 * line where its rule comes from and its link written out, for copying (a terminal without links has it written on
 * the line already), then the block the coding agent read. A rule with no link (no dashboard was known) has no
 * `why?`: a link to nowhere would only mislead. A Merge Assist note names no rule: its `conflict` has its line instead.
 */
export function formatOmpSteer(
  content: string,
  rules: readonly SteerRule[],
  options: { expanded: boolean; hyperlinks: boolean; mark: string },
  theme: SteerTheme,
  conflict?: ConflictNotice,
): SteerRow[] {
  const ruleRows = rules.flatMap(rule => {
    const { url } = rule;
    const headline: SteerRow = {
      detail: false,
      text: `${headerText(rule, options.mark, theme)}${url === undefined ? "" : linkText("why?", url, options.hyperlinks, theme)}`,
    };
    if (!options.expanded) return [headline];
    const drawn: SteerRow[] = [headline];
    if (rule.origin !== undefined) drawn.push({ detail: true, text: theme.fg("dim", terminalText(rule.origin)) });
    if (url !== undefined && options.hyperlinks) {
      drawn.push({ detail: true, text: `${theme.fg("dim", "why?")} ${hyperlink(url, theme.fg("mdLink", terminalText(url)))}` });
    }
    return drawn;
  });
  const rows = [...ruleRows, ...(conflict === undefined ? [] : conflictRows(conflict, options, theme))];
  if (rows.length === 0 || !options.expanded) return rows;
  const block = content.split("\n").filter(line => line.trim() !== "");
  return [...rows, ...block.map(line => ({ detail: true, text: theme.fg("dim", terminalText(line)) }))];
}

/**
 * Handles only the escape sequences `formatOmpSteer` emits: single-layer SGR from `theme.fg` / `rerailMark`
 * (no nested SGR stacks) and BEL-terminated OSC 8 links from `hyperlink`. Column width counts East Asian
 * Wide/Fullwidth characters and default-presentation emoji as 2 cells, and combining marks / ZWJ / variation
 * selectors as 0 cells.
 */
const ANSI_ESCAPE = /\u001b(?:\[[0-9:;]*m|\]8;;[^\u0007]*\u0007)/gu;
const ROW_TOKEN = /\u001b(?:\[[0-9:;]*m|\]8;;[^\u0007]*\u0007)| +|[^\u001b ]+/gu;
const ZERO_WIDTH = /^[\p{Mn}\p{Me}\u200d\ufe00-\ufe0f]$/u;
const WIDE_EMOJI = /^\p{Emoji_Presentation}$/u;
const CLOSE_LINK = "\u001b]8;;\u0007";
const RESET_SGR = "\u001b[0m";

interface AnsiState {
  sgr: string;
  link: string;
}

interface RowPiece {
  readonly space: boolean;
  raw: string;
  width: number;
}

function isEastAsianWide(cp: number): boolean {
  return (cp >= 0x1100 && cp <= 0x115f)
    || cp === 0x2329 || cp === 0x232a
    || (cp >= 0x2e80 && cp <= 0xa4cf && cp !== 0x303f)
    || (cp >= 0xac00 && cp <= 0xd7a3)
    || (cp >= 0xf900 && cp <= 0xfaff)
    || (cp >= 0xfe10 && cp <= 0xfe19)
    || (cp >= 0xfe30 && cp <= 0xfe6f)
    || (cp >= 0xff01 && cp <= 0xff60)
    || (cp >= 0xffe0 && cp <= 0xffe6)
    || (cp >= 0x20000 && cp <= 0x3fffd);
}

function charWidth(char: string): number {
  if (ZERO_WIDTH.test(char)) return 0;
  const cp = char.codePointAt(0)!;
  return isEastAsianWide(cp) || WIDE_EMOJI.test(char) ? 2 : 1;
}

function stringWidth(text: string): number {
  let width = 0;
  for (const char of text) width += charWidth(char);
  return width;
}

function applyEscape(state: AnsiState, escape: string): void {
  if (escape.startsWith("\u001b]8;;")) {
    state.link = escape === CLOSE_LINK ? "" : escape;
    return;
  }
  state.sgr = escape === RESET_SGR || escape === "\u001b[m" || escape === "\u001b[39m" || escape === "\u001b[22m"
    ? ""
    : escape;
}

function applyEscapesIn(state: AnsiState, raw: string): void {
  for (const [escape] of raw.matchAll(ANSI_ESCAPE)) applyEscape(state, escape);
}

const closeEscapes = (state: AnsiState): string => `${state.link === "" ? "" : CLOSE_LINK}${state.sgr === "" ? "" : RESET_SGR}`;
const openEscapes = (state: AnsiState): string => `${state.sgr}${state.link}`;
const visibleWidth = (text: string): number => stringWidth(text.replace(ANSI_ESCAPE, ""));

function tokenizeRow(text: string): RowPiece[] {
  const pieces: RowPiece[] = [];
  for (const [token] of text.matchAll(ROW_TOKEN)) {
    if (token.startsWith(" ")) {
      pieces.push({ space: true, raw: token, width: token.length });
      continue;
    }
    const width = token.startsWith("\u001b") ? 0 : stringWidth(token);
    const previous = pieces.at(-1);
    if (previous !== undefined && !previous.space) {
      previous.raw += token;
      previous.width += width;
    } else {
      pieces.push({ space: false, raw: token, width });
    }
  }
  return pieces;
}

function hardWrapPiece(raw: string, inner: number, pad: string, state: AnsiState, lines: string[]): { current: string; col: number } {
  let current = `${pad}${openEscapes(state)}`;
  let col = 0;
  for (const [part] of raw.matchAll(ROW_TOKEN)) {
    if (part.startsWith("\u001b")) {
      applyEscape(state, part);
      current += part;
      continue;
    }
    for (const char of part) {
      const width = charWidth(char);
      if (col > 0 && col + width > inner) {
        lines.push(`${current}${closeEscapes(state)}`);
        current = `${pad}${openEscapes(state)}`;
        col = 0;
      }
      current += char;
      col += width;
    }
  }
  return { current, col };
}

function wrapRow(text: string, indent: number, width: number): string[] {
  if (Number.isNaN(width) || width <= 0) return [];
  const cols = Math.floor(width);
  const left = Math.min(indent, Math.max(0, cols - 1));
  const right = cols - left > MARGIN ? MARGIN : 0;
  const inner = Math.max(1, cols - left - right);
  const pad = " ".repeat(left);
  if (visibleWidth(text) <= inner) return [`${pad}${text}`];

  const state: AnsiState = { sgr: "", link: "" };
  const lines: string[] = [];
  let current = pad;
  let col = 0;
  let hasContent = false;
  let pendingSpace = "";
  let pendingWidth = 0;

  for (const piece of tokenizeRow(text)) {
    if (piece.space) {
      if (col === 0 && lines.length === 0 && piece.width <= inner) {
        current += piece.raw;
        col += piece.width;
      } else if (col > 0) {
        pendingSpace += piece.raw;
        pendingWidth += piece.width;
      }
      continue;
    }
    if (piece.width === 0) {
      if (pendingWidth > 0 && col + pendingWidth <= inner) {
        current += pendingSpace;
        col += pendingWidth;
        pendingSpace = "";
        pendingWidth = 0;
      }
      current += piece.raw;
      applyEscapesIn(state, piece.raw);
      continue;
    }
    if (col + pendingWidth + piece.width > inner) {
      if (hasContent) lines.push(`${current}${closeEscapes(state)}`);
      current = `${pad}${openEscapes(state)}`;
      col = 0;
      hasContent = false;
      pendingSpace = "";
      pendingWidth = 0;
    } else if (pendingWidth > 0) {
      current += pendingSpace;
      col += pendingWidth;
      pendingSpace = "";
      pendingWidth = 0;
    }
    if (col + piece.width <= inner) {
      current += piece.raw;
      col += piece.width;
      hasContent = true;
      applyEscapesIn(state, piece.raw);
    } else {
      ({ current, col } = hardWrapPiece(piece.raw, inner, pad, state, lines));
      hasContent = col > 0;
    }
  }
  if (col > 0 || lines.length === 0) lines.push(current);
  return lines;
}

/** Renders `rows` to `width`, padding each line (and wrapped continuations) by its margin and detail indent. */
export function renderSteerRows(rows: readonly SteerRow[], width: number): string[] {
  return rows.flatMap(row => wrapRow(row.text, MARGIN + (row.detail ? DETAIL_INDENT : 0), width));
}

/**
 * Draws `rerail.rule` messages, and the `rerail.steer-line` the person sees for steers that rode a tool result, as the
 * steer's one line per rule instead of OMP's default card, which repeats the whole model-facing block under the message
 * type, and a Merge Assist note as its conflict's line. The model still receives a `rerail.rule` message's full
 * `content`. Returns an OMP `ExtensionRows` renderer (`{ render(width) }`), keeping the extension free of bundled TUI
 * copies; with neither a rule nor a conflict in the message's details, the renderer declines and OMP's default card
 * shows the content.
 */
export function registerOmpSteerRenderer(
  pi: Pick<ExtensionAPI, "registerMessageRenderer">,
  hyperlinks: () => boolean = terminalDrawsHyperlinks,
  mark: () => string = () => rerailMark(colourDepth()),
): void {
  for (const customType of [RULE_MESSAGE_TYPE, STEER_LINE_MESSAGE_TYPE]) {
    pi.registerMessageRenderer(customType, ({ content, details }, { expanded }, theme): ExtensionRows | undefined => {
      const text = typeof content === "string"
        ? content
        : content.flatMap(block => (block.type === "text" ? [block.text] : [])).join("\n");
      const rows = formatOmpSteer(text, detailRules(details), { expanded, hyperlinks: hyperlinks(), mark: mark() }, theme, detailConflict(details));
      if (rows.length === 0) return undefined;
      return { render: width => renderSteerRows(rows, width) };
    });
  }
}
