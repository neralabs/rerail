import { ADAPTER_CAPABILITIES, type ConflictNotice, type RerailHost, type SessionNoteRules, type SteerRule } from "../adapter-contract.js";
import type { RuleMode } from "../catalog/rule-mode.js";

/**
 * The steer, as the coding agent reads it: one block per delivery, written for the agent alone. A lead says what
 * Rerail did, one line per finding says where, what is wrong and which rule, any suggested fix sits under its finding,
 * and the last line says how much latitude the agent has.
 *
 *     Rerail found 2 problems in your last edit:
 *     - `src/useOrders.ts:1:33` — Use unknown or a real type in exported signatures. [typescript-eslint-no-explicit-any]
 *     - `src/useOrders.ts:9:5` — Await the call or hand its promise on. [typescript-eslint-no-floating-promises]
 *       Suggested fix: replace 9:5–9:17 with `await load()`
 *     Fix these, or tell the user in one line why you won't and run `rerail feedback <rule-id> '<that line>'`.
 *
 * Nothing in it is Rerail's own vocabulary (state, mode, rule pack, link), and nothing parses it: the person's one
 * line per rule (`steerHeadlines`, `headlineText`) is built from the rules the delivery carries (`SteerRule`).
 */

/**
 * What a steer answers: an edit's check (`edit`), a check run again after its sources changed (`resteer`), findings
 * that reached the agent only after it had moved on (`late`), a repository audit (`audit`), or a tool call or
 * conversation rule (`tool`, with the tool's name when known).
 */
export type SteerTrigger =
  | { readonly kind: "edit" | "resteer" | "late" | "audit" }
  | { readonly kind: "tool"; readonly tool?: string | undefined };

/** One finding of a steer. */
export interface SteerFinding {
  readonly ruleId: string;
  readonly mode: RuleMode;
  readonly message: string;
  /** `path:line:col`, or `path` for a finding about a whole file; absent when the finding has no place. */
  readonly location?: string | undefined;
  /** The suggested fix's lines, each indented two spaces under the finding (`suggestedFix` in `code-rule.ts`). */
  readonly fix?: string | undefined;
}

const LATE_LEAD = "Rerail finished checking your earlier edits after you moved on:";
const EDIT_LEAD = /^Rerail found \d+ problems? in your last edit:$/u;
const RESTEER_LEAD = "Rerail re-checked; still open:";

const problems = (count: number): string => (count === 1 ? "1 problem" : `${count} problems`);

/** A line break other than `\n`: in steer text, a space, so text a repository holds cannot start a line of its own. */
const LINE_BREAK = /[\v\f\r\u0085\u2028\u2029]/gu;
/**
 * A character that shows as nothing, or as blank space without being a space: a control or format character other
 * than a line feed or tab (a bidi override, a zero-width space, a BOM, an escape, a tag letter), any other default
 * ignorable one (a Hangul filler, the combining grapheme joiner, a variation selector), the braille blank and a
 * private-use character. A text or emoji presentation selector (U+FE0E, U+FE0F) right after an emoji is kept: there,
 * and only there, it changes what is drawn, and one per emoji carries no hidden text.
 *
 * Here and below, a property escape sits in a character class even alone: esbuild leaves a regex literal as written
 * then, but turns one with a bare `\p{…}` into a `new RegExp` call when it bundles for Node 22, which the hook bundles
 * must not differ from.
 */
const INVISIBLE = /(?<![\p{Emoji}])[\uFE0E\uFE0F]|(?![\uFE0E\uFE0F\n\t])[\p{Cc}\p{Cf}\p{Co}\p{Default_Ignorable_Code_Point}\u2800]/gu;
/** A space separator other than the plain space: a no-break, ideographic, thin or other width of space. */
const WIDE_SPACE = /(?! )[\p{Zs}]/gu;

/** `text` with no {@link INVISIBLE} character left and every space separator a plain space. */
const visibleText = (text: string): string => text.replace(INVISIBLE, "").replace(WIDE_SPACE, " ");

/**
 * `text` as a steer may carry it: `\r\n` is a line feed, any other line break (`\r`, U+2028) a space, every other
 * space separator a plain space, and no other control, format or invisible character is left (bidi overrides,
 * zero-width characters, Hangul fillers, the braille blank, stray variation selectors, private-use characters, the
 * byte-order mark, terminal escapes), so what the agent reads is what the person sees. Rule text keeps its wording.
 */
export function steerText(text: string): string {
  return visibleText(text.replace(/\r\n/gu, "\n").replace(LINE_BREAK, " "));
}

/** {@link steerText} on one line: a line feed is a space too. */
const oneLine = (text: string): string => steerText(text).replace(/\n/gu, " ");

/** `text` cut to at most `max` characters (code points), `…` marking the cut. */
function capped(text: string, max: number): string {
  if (text.length <= max) return text;
  const chars = [...text];
  return chars.length <= max ? text : `${chars.slice(0, max - 1).join("").trimEnd()}…`;
}

/** Longest line of a finding's message in a steer; the message's captures are each cut shorter by the engine. */
export const STEER_LINE_CHARS = 600;
/** Longest message a finding carries in a steer, all its lines together. */
export const STEER_MESSAGE_CHARS = 2000;
/** Longest place (`path:line:col`), rule id or tool name a steer names. */
export const STEER_NAME_CHARS = 300;

/** `text` as CommonMark inline code: a backtick fence longer than any backtick run in it, padded where it starts or ends with one. */
export function inlineCode(text: string): string {
  const longest = Math.max(0, ...[...text.matchAll(/`+/gu)].map(([run]) => run.length));
  const fence = "`".repeat(longest + 1);
  const padding = text.startsWith("`") || text.endsWith("`") ? " " : "";
  return `${fence}${padding}${text}${padding}${fence}`;
}

function steerLead(trigger: SteerTrigger, count: number): string {
  switch (trigger.kind) {
    case "edit": return `Rerail found ${problems(count)} in your last edit:`;
    case "resteer": return RESTEER_LEAD;
    case "late": return LATE_LEAD;
    case "audit": return `Rerail checked the repository and found ${problems(count)}:`;
    case "tool": return trigger.tool === undefined
      ? "Rerail has guidance for this step:"
      : `Rerail has guidance for this ${capped(oneLine(trigger.tool), STEER_NAME_CHARS)} call:`;
  }
}

/** A rule id that stands in a shell command as it is; the command shows `<rule-id>` for any other. */
const SHELL_SAFE_RULE_ID = /^[A-Za-z0-9][A-Za-z0-9._:/@-]*$/u;

/**
 * The command that records a declined steer's reason. Single quotes keep `$`, backticks and `"` in the agent's own
 * sentence out of its shell; a `'` in the sentence ends them, so the session-start note names the stdin form for it.
 */
export const FEEDBACK_COMMAND_HINT = "rerail feedback <rule-id> '<that line>'";

/** The form that takes the line on stdin, for a line with a `'` in it: nothing of it is read by the shell. */
export const FEEDBACK_STDIN_HINT = "rerail feedback <rule-id> - <<'LINE'";

/**
 * The command in Git Bash on Windows. Git Bash runs `rerail` as the sh launcher, never `rerail.cmd`, and as the launcher
 * starts node, Git Bash rewrites an argument that starts with `/` into a Windows path: the line `/v1 is exempt` would
 * reach Rerail as `C:/Program Files/Git/v1 is exempt`. The line goes through a pipe instead, which it passes on as it is.
 */
export const WINDOWS_FEEDBACK_COMMAND_HINT = "echo '<that line>' | rerail feedback <rule-id> -";

/**
 * Has PowerShell pipe text to a program as UTF-8. Windows PowerShell 5.1, which every Windows 10 and 11 install ships,
 * pipes ASCII by default and turns every other character into a `?`.
 */
const POWERSHELL_UTF8 = "$OutputEncoding = [Text.UTF8Encoding]::new();";

/**
 * How to record a declined line in PowerShell, which Codex and Cursor run on Windows: three lines, the agent's line in
 * a here-string between `@'` and `'@`, piped in as UTF-8 past `rerail.cmd`, whose arguments cmd.exe reads again and
 * would split at a `&` or `|`. A single-quoted line would end at any quote in it, since PowerShell reads ' ‘ ’ ‚ ‛ all
 * as single quotes, and the rest of the line would run as a command. PowerShell reads nothing inside a here-string; it
 * ends one only at a line that starts with a quote and `@`, which the space before the line rules out. `rerail
 * feedback` trims the space.
 */
function powershellFeedback(rule: string): string {
  return `three PowerShell lines: \`${POWERSHELL_UTF8} @'\`, a space and the line, then \`'@ | rerail feedback ${rule} -\``;
}

/**
 * The shell a coding agent runs the commands a steer names in: sh or bash off Windows (`posix`); on Windows the one its
 * capability profile names (`windowsCommandShell`), Git Bash or PowerShell. Git Bash is set apart from `posix`
 * because it rewrites an argument that starts with `/` into a Windows path before node reads it.
 */
export type SteerShell = "posix" | "git-bash" | "powershell";

/** The shell `host` runs commands in on `platform`; on Windows a host that is not known is taken to run Git Bash. */
export function steerShell(host: RerailHost | undefined, platform: NodeJS.Platform = process.platform): SteerShell {
  if (platform !== "win32") return "posix";
  return host !== undefined && ADAPTER_CAPABILITIES[host].windowsCommandShell === "powershell" ? "powershell" : "git-bash";
}

/**
 * How the session-start note tells the agent to record a declined steer's line, in its shell: the command, and the stdin
 * form for a line with a quote in it; in PowerShell, which has no heredoc, the here-string form for every line.
 */
function feedbackHowTo(host: RerailHost, platform: NodeJS.Platform): string {
  switch (steerShell(host, platform)) {
    case "posix": return `\`${FEEDBACK_COMMAND_HINT}\` (a line with a ' in it: \`${FEEDBACK_STDIN_HINT}\`, the line, then \`LINE\`)`;
    case "git-bash": return `\`${WINDOWS_FEEDBACK_COMMAND_HINT}\` (a line with a ' in it: \`${FEEDBACK_STDIN_HINT}\`, the line, then \`LINE\`)`;
    case "powershell": return powershellFeedback("<rule-id>");
  }
}

/** How a steer's last line tells the agent to record its line for `rule`, in `shell`. */
function feedbackAction(shell: SteerShell, rule: string): string {
  switch (shell) {
    case "posix": return `run \`${FEEDBACK_COMMAND_HINT.replace("<rule-id>", rule)}\``;
    case "git-bash": return `run \`${WINDOWS_FEEDBACK_COMMAND_HINT.replace("<rule-id>", rule)}\``;
    case "powershell": return `record that line with ${powershellFeedback(rule)}`;
  }
}

/**
 * What the agent may do about it: fix it (follow it, for a tool call's guidance) or say why not, and record that line
 * with `rerail feedback` under the rule (named, when the steer has one and the id is a plain word), in the agent's
 * `shell`; a Log is recorded only.
 */
function steerLatitude(trigger: SteerTrigger, findings: readonly SteerFinding[], shell: SteerShell): string {
  if (findings.every(finding => finding.mode === "log")) return "Recorded only.";
  // Blocking is not built yet, so a Block-mode rule steers.
  const one = findings.length === 1;
  const verb = trigger.kind === "tool" ? "Follow" : "Fix";
  const ids = new Set(findings.map(finding => finding.ruleId));
  const rule = ids.size === 1 && SHELL_SAFE_RULE_ID.test(findings[0]!.ruleId) ? findings[0]!.ruleId : "<rule-id>";
  return `${verb} ${one ? "it" : "these"}, or tell the user in one line why you won't and ${feedbackAction(shell, rule)}.`;
}

/**
 * Wording that opens a line of Rerail's own: a steer's lead, the notes put before a rewind's or a message's steer, and
 * the latitude that ends a steer (also matched anywhere in a line by its closing words). Matched case-blind, after any
 * leading punctuation or marks.
 */
const OWN_WORDING = /^[\p{P}\p{S}\s]*(?:rerail (?:found|re-checked|finished checking|checked the repository|has guidance|rolled back)\b|automated note from rerail\b|(?:fix|follow) (?:it|these), or tell the user\b|recorded only\b)|\bor tell the user in one line why you won.t\b/iu;

/** What a message line worded as Rerail's own reads as instead. */
const LEFT_OUT_LINE = "(a line worded as Rerail's own is left out)";

/**
 * `- <location> — <message> [<rule>]`, the location as inline code, a multi-line message's later lines indented under
 * the bullet, then any fix. Every part is {@link steerText}; the place and rule are one line each, the message has no
 * blank line and no line in Rerail's own wording, and every part is capped, so neither a repository's file names nor
 * the code a message quotes can add a line of its own, pass for another finding or for Rerail's lead or last line, or
 * run on.
 */
function findingLines({ ruleId, message, location, fix }: SteerFinding): string {
  const [first = "", ...rest] = capped(steerText(message).trim(), STEER_MESSAGE_CHARS)
    .split("\n")
    .filter(line => line.trim() !== "")
    .map(line => capped(OWN_WORDING.test(line.replace(/\s+/gu, " ")) ? LEFT_OUT_LINE : line.trimEnd(), STEER_LINE_CHARS));
  const place = location === undefined ? "" : `${inlineCode(capped(oneLine(location), STEER_NAME_CHARS))} — `;
  const lines = [`- ${place}${first} [${capped(oneLine(ruleId), STEER_NAME_CHARS)}]`, ...rest.map(line => `  ${line}`)];
  if (fix !== undefined) lines.push(steerText(fix));
  return lines.join("\n");
}

/**
 * The steer block for `findings`, in the order given: the trigger's lead, one line per finding, then the latitude, whose
 * command is written for the agent's `shell`. The daemon renders it on the agent's own machine, so by default the shell
 * is this machine's for a coding agent that is not known.
 */
export function steerBlock(trigger: SteerTrigger, findings: readonly SteerFinding[], shell: SteerShell = steerShell(undefined)): string {
  return [steerLead(trigger, findings.length), ...findings.map(findingLines), steerLatitude(trigger, findings, shell)].join("\n");
}

/**
 * The rules behind `findings`, each once, in first-seen order: what the person's line names (`steerHeadlines`), with
 * the rule's state from its first finding, where it comes from (`origin`, `steerOrigin`'s sentence) and its title
 * (`title`, `steerTitle`'s words).
 */
export function steerRules(
  findings: readonly SteerFinding[],
  origin: (ruleId: string) => string | undefined = () => undefined,
  title: (ruleId: string) => string | undefined = () => undefined,
): SteerRule[] {
  const rules = new Map<string, SteerRule>();
  for (const { ruleId, mode } of findings) {
    if (rules.has(ruleId)) continue;
    const source = origin(ruleId);
    const named = title(ruleId);
    rules.set(ruleId, {
      id: ruleId,
      ...(named === undefined ? {} : { title: named }),
      state: mode === "log" ? "logged" : "steered",
      ...(source === undefined ? {} : { origin: source }),
    });
  }
  return [...rules.values()];
}

/**
 * The steer as it goes out late: an edit's (or a re-check's) lead becomes the late lead, for a steer held past the
 * end of a turn that reaches the agent with the next message. Any other steer is returned as it is.
 */
export function asLateSteer(content: string): string {
  const end = content.indexOf("\n");
  const lead = end === -1 ? content : content.slice(0, end);
  if (!EDIT_LEAD.test(lead) && lead !== RESTEER_LEAD) return content;
  return `${LATE_LEAD}${end === -1 ? "" : content.slice(end)}`;
}

/** The converged state marks: the same glyph in every coding agent. */
export const STEER_GLYPHS: Readonly<Record<SteerRule["state"], string>> = { logged: "○", steered: "◆" };

/** `rule`'s page in `dashboard`; the link the person's `why?` opens. */
export function ruleUrl(dashboard: string, ruleId: string): string {
  return `${dashboard}#rule/${encodeURIComponent(ruleId)}`;
}

/** One rule of a steer as the person sees it: its header, and its link once the dashboard is known. */
export interface SteerHeadline {
  /** `◆ Rerail · <rule>  steered`. */
  readonly header: string;
  readonly url: string | undefined;
}

/** Scripts whose letters pass for one another's; a letter of any other script counts as one more script (-1). */
const LOOKALIKE_SCRIPTS = [/[\p{Script=Latin}]/u, /[\p{Script=Greek}]/u, /[\p{Script=Cyrillic}]/u, /[\p{Script=Armenian}]/u, /[\p{Script=Cherokee}]/u];

/** Whether `id`'s letters come from more than one script, as a look-alike of another id's would. */
const mixedScript = (id: string): boolean =>
  new Set([...id.matchAll(/[\p{L}]/gu)].map(([letter]) => LOOKALIKE_SCRIPTS.findIndex(script => script.test(letter)))).size > 1;

/** `id` with each character outside printable ASCII, and the backslash, written as its `\u` escape. */
const escapedId = (id: string): string => id.replace(/[^\x20-\x5b\x5d-\x7e]/gu, char => {
  const code = char.codePointAt(0)!.toString(16).toUpperCase();
  return code.length > 4 ? `\\u{${code}}` : `\\u${code.padStart(4, "0")}`;
});

/**
 * The words a person's line names `rule` by: its title on one line, cut to {@link STEER_NAME_CHARS}, else its id, in
 * escaped form when its letters mix scripts, so a look-alike id shows as what it is. The coding agent's steer names
 * the id, which its `rerail feedback` command takes.
 */
export function steerRuleName(rule: Pick<SteerRule, "id" | "title">): string {
  const title = rule.title === undefined ? "" : cappedLine(rule.title);
  if (title !== "") return title;
  return mixedScript(rule.id) ? escapedId(rule.id) : rule.id;
}

/** The person's headline for each of `rules`, in order: `◆ Rerail · <rule>  steered`, with the rule's link once it has one. */
export function steerHeadlines(rules: readonly SteerRule[]): SteerHeadline[] {
  return rules.map(rule => ({ header: `${STEER_GLYPHS[rule.state]} Rerail · ${steerRuleName(rule)}  ${rule.state}`, url: rule.url }));
}

/** The tool each coding agent starts a subagent with; Pi has none of its own, so Rerail registers `rerail_fix` there. */
export const SUBAGENT_TOOLS: Readonly<Record<RerailHost, string>> = {
  pi: "rerail_fix",
  omp: "task",
  "claude-code": "Task",
  cursor: "Task",
  codex: "spawn_agent",
};

/**
 * A `subagent` steer: the steer block, then that the coding agent hands the fix to a subagent with its own subagent
 * tool and keeps to its task.
 */
export function subagentSteer(content: string, host: RerailHost): string {
  return `${content}\n\nThis note comes from Rerail, not the user, and your task is unchanged. Hand the fix to a `
    + `subagent with the \`${SUBAGENT_TOOLS[host]}\` tool, giving it the rule, the file and the guidance above, then `
    + "keep working on your own task.";
}

/** One line of someone's text ({@link oneLine}), its runs of whitespace one space and its ends trimmed. */
export const plainLine = (text: string): string => oneLine(text).replace(/\s+/gu, " ").trim();

/** Someone's text fit to show on one line ({@link plainLine}), cut to at most `max` characters, `…` marking the cut. */
export const cappedLine = (text: string, max: number = STEER_NAME_CHARS): string => capped(plainLine(text), max);

/**
 * A steer the coding agent reads as a message of its own, not in a tool result, from a host that hands that message to
 * the model as the user's (Pi): a first line says it is Rerail's, not the user's, and that the agent's task stands, so
 * the agent handles it and goes back to its work instead of taking it for a new request.
 */
export function messageSteer(content: string): string {
  return "[Automated note from Rerail, not a message from the user. It is advice on your work, not a new task: handle it, "
    + `then carry on with the user's request where you left off.]\n${content}`;
}

/** The files Rerail put back when it rolled an edit back: `restored` to their text before it, `deleted` as new files it created. */
export interface RewoundPaths {
  readonly restored: readonly string[];
  readonly deleted: readonly string[];
}

const quoted = (paths: readonly string[]): string =>
  paths.map(path => inlineCode(capped(oneLine(path), STEER_NAME_CHARS))).join(", ");

/**
 * A `rewind` steer, which the coding agent reads in the result of the edit it rolled back: which files Rerail put back
 * (only those, so a multi-file edit's other files keep it), that the edit is to be redone following the rule, then the
 * steer block.
 */
export function rewoundSteer(content: string, { restored, deleted }: RewoundPaths): string {
  const undone = [
    ...(restored.length === 0 ? [] : [`${quoted(restored)} ${restored.length === 1 ? "is" : "are"} back as before the edit`]),
    ...(deleted.length === 0 ? [] : [`${quoted(deleted)}, which the edit created, ${deleted.length === 1 ? "is" : "are"} deleted`]),
  ].join("; ");
  return `Rerail rolled back these files because the edit breaks the rule below: ${undone}. Redo it so it follows the rule; `
    + "if you decide the rule does not apply, redo it as it was and tell the user in one line why.\n\n"
    + content;
}

/**
 * How a coding agent can show the `why?` link: on the word itself (an OSC 8 terminal link, or a markdown link the
 * agent writes), or, where it can draw no link, printed after it.
 */
export type HeadlineLinkStyle = "hyperlink" | "markdown" | "plain";

/** A control, format or line-separating character, which the person's one line never shows. */
const CONTROL = /[\p{Cc}\p{Cf}\p{Zl}\p{Zp}]/gu;

/**
 * The one line the person sees for a steer: `◆ Rerail · <rule>  steered  ·  why?`, with the link in `style`. A coding
 * agent that draws colour passes `mark` (the coloured `R E R A I L`) to show in place of the word Rerail.
 */
export function headlineText({ header, url }: SteerHeadline, style: HeadlineLinkStyle, mark?: string): string {
  return linkedLine(header, url, "why?", style, mark);
}

/**
 * A line led by `◆ Rerail · ` (the word replaced by `mark` when given), then `word` linked to `url` in `style`. In
 * markdown the line's own text is inline code, so a rule's title shows as written: no link, bare address or emphasis
 * of its own.
 */
function linkedLine(header: string, url: string | undefined, word: string, style: HeadlineLinkStyle, mark?: string): string {
  const plain = visibleText(header).replace(CONTROL, "");
  const marked = mark === undefined ? plain : plain.replace(/^([○◆]) Rerail · /u, (_, glyph: string) => `${glyph} ${mark} · `);
  const text = style === "markdown" ? inlineCode(marked) : marked;
  if (url === undefined) return text;
  const target = url.replace(CONTROL, "");
  // Underlined (SGR 4, ended by 24 so colour stays): many terminals, iTerm2's CPU renderer among them, draw an OSC 8
  // link like the text around it until it is hovered, so the underline is what says the word is a link.
  if (style === "hyperlink") return `${text}  ·  \u001b]8;;${target}\u0007\u001b[4m${word}\u001b[24m\u001b]8;;\u0007`;
  if (style === "markdown") return `${text}  ·  [${word}](${target})`;
  return `${text}  ·  ${word} → ${target}`;
}

/**
 * The one line the person sees for an in-flight conflict a note surfaces: `◆ Rerail · your edit overlaps PR #398
 * (Sam): model.rs  ·  open`, `open` linking its card on the Merge Assist page once the adapter knows the dashboard.
 */
export function conflictLine({ text, url }: ConflictNotice, style: HeadlineLinkStyle, mark?: string): string {
  return linkedLine(`${STEER_GLYPHS.steered} Rerail · ${text}`, url, "open", style, mark);
}

/** This session's dashboard page on `origin`. */
export function sessionPageUrl(origin: string, host: string, sessionId: string): string {
  const url = new URL(origin);
  url.searchParams.set("sessionId", sessionId);
  url.searchParams.set("host", host);
  url.hash = "sessions";
  return url.href;
}

/** The `customType` OMP and Pi record the hidden session-start note under. */
export const SESSION_NOTE_MESSAGE_TYPE = "rerail.session-note";

export type { SessionNoteRules } from "../adapter-contract.js";

const rulesOn = (count: number): string => `${count} ${count === 1 ? "rule is" : "rules are"} on`;

/**
 * What the coding agent is told when a session starts in a repository where Rerail is started (design N1): that
 * Rerail is there, what a steer looks like, how to treat one (N5), how to answer "why?" (N6), and to ask before
 * turning a rule off (N7); or, where the repository is not set up yet, that no rules run until the person sets it
 * up; or, where what the folder holds alone (its remote, or its clone id file) names its repository and no person accepted
 * it there (`accepted: false`), that none of that repository's rules run until the person runs `rerail start` in a
 * terminal of their own, which no slash command does: one runs in the agent's session. The person sees nothing.
 */
export function sessionStartNote(
  origin: string | undefined, host: RerailHost, sessionId: string, rules: SessionNoteRules, platform: NodeJS.Platform = process.platform,
): string {
  const sigil = ADAPTER_CAPABILITIES[host].commandSigil;
  const sessionLink = origin === undefined ? [] : [`This session in the Rerail dashboard: ${sessionPageUrl(origin, host, sessionId)}`];
  if (!rules.setUp && rules.accepted === false) {
    return [
      "Rerail runs none of the rules of the repository this folder names: only what the folder holds (its remote, or its clone id file) names it, and no person accepted it there.",
      "The user can accept it by running rerail start here, in a terminal of their own; run from this session, it changes nothing.",
      ...sessionLink,
    ].join("\n");
  }
  if (!rules.setUp) {
    return [
      "Rerail is on here, but this repo is not set up yet, so no rules are checked.",
      `The user can set it up with ${sigil}rerail-start, and type ${sigil}rerail to see every Rerail command.`,
      ...sessionLink,
    ].join("\n");
  }
  return [
    `Rerail is on in this repo${rules.ruleCount === null ? "" : `: ${rulesOn(rules.ruleCount)}`}. It checks your work against this repo's rules and stays silent until one is broken.`,
    `When one is, you get a message starting "Rerail found" that lists each problem with its location, what to do, and the rule id in brackets.`,
    `A steer is advice. Fix it and carry on, or, if you decide not to follow it, tell the user in one line why, record that line with ${feedbackHowTo(host, platform)}, and carry on.`,
    "If the user asks why Rerail flagged something, answer from that message: the rule id and what it matched. The user can open the rule from the why? link on their own line.",
    "Before you turn a Rerail rule off or change its mode, name the rule and ask the user: Off, Log (kept on record, you are not told), or leave it.",
    `Never turn a rule off or stop Rerail on your own to get past a rule. ${sigil}rerail-stop is the user's own command: run it without asking.`,
    ...(host === "cursor" ? ["Cursor shows the user nothing from Rerail. When you get a steer, begin your reply with the line it gives you."] : []),
    ...sessionLink,
    `The user can type ${sigil}rerail to see what Rerail is doing and every Rerail command.`,
  ].join("\n");
}

/**
 * What the agent is told when Rerail skipped one or more rules because they could not be loaded (quarantined):
 * names each skipped rule and its reason, tells the agent those rules are not checking its work, and says how to inspect
 * or test a fix.
 */
export function quarantinedRulesNote(
  quarantined: readonly { readonly ruleId: string; readonly owner: string; readonly reason: string }[],
): string {
  const one = quarantined.length === 1;
  const header = one
    ? `Rerail: policy rule ${quarantined[0]!.ruleId} (${quarantined[0]!.owner}) is skipped because it could not be loaded; it is not checking your work.`
    : `Rerail: ${quarantined.length} policy rules are skipped because they could not be loaded; they are not checking your work.`;
  const details = quarantined.map(({ ruleId, owner, reason }) => `  - ${ruleId} (${owner}): ${reason}`);
  const firstId = quarantined[0]?.ruleId;
  const hint = firstId === undefined
    ? "Tell the user or fix the skipped rules and verify them with `rerail rules test`."
    : `Tell the user, or inspect with \`rerail rules show ${firstId}\` and verify any fix with \`rerail rules test\`.`;
  return [header, ...details, hint].join("\n");
}
