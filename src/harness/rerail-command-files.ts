import { ADAPTER_CAPABILITIES } from "../engine/adapter-contract.js";
import type { Shell } from "../engine/command-line.js";
import {
  bugReportInstructions,
  commandFence,
  createRuleInstructions,
  uninstallInstructions,
  showMeInstructions,
  RERAIL_COMMANDS,
  type RerailCommand,
  type RerailCommandName,
} from "./rerail-commands.js";
import { SETUP_FLAGS } from "./setup-screens.js";

/** Coding agents that read Rerail commands from files: slash commands (Claude Code, Cursor) or skills (Codex). */
export type CommandFileAgent = "claude-code" | "cursor" | "codex";

export interface CommandFileContext {
  /** The launcher, `<node> <root>/dist/cli/cli.js`, quoted for a POSIX shell: on Windows, Git Bash's single quotes. */
  cli: string;
  /** The installed package root the launcher belongs to. */
  packageRoot: string;
  /**
   * The stable launcher (`~/.rerail/bin/rerail`), quoted as set-up quotes it: set-up's answer commands start with
   * it, or with `rerail setup` until it exists.
   */
  setupLauncher: string;
  /**
   * The launcher as PowerShell runs it, `& '<node>' '<root>/dist/cli/cli.js'`, since PowerShell refuses a line that
   * starts with a quoted path; set on Windows, where an agent whose profile names PowerShell (`windowsCommandShell`)
   * gets it.
   */
  powershellCli?: string;
}

/** What a command's body is built from: the context, with the launcher written for the agent's shell. */
type AgentCommandContext = CommandFileContext & { shell: Shell };

/** Marks a Codex skill as installed by Rerail, so registration only ever replaces or removes its own. */
export const MANAGED_SKILL_MARKER = "<!-- Managed by @neralabs/rerail -->";

interface CommandBody {
  text: string;
  /** Exact launcher invocations a Claude Code command may run without asking; `*` ends an open argument list. */
  allowed: readonly string[];
}

const REPORT_VERBATIM = "Do not run anything else. If the command fails, show the error and stop.";

/** Codex runs the launcher only through its own approval boundary; a sandbox cannot reach the loopback daemon. */
const CODEX_APPROVAL = [
  "Run the command through Codex's normal local-execution approval (`sandbox_permissions: \"require_escalated\"`),",
  "with a one-line reason that it reads or changes Rerail on this computer. If approval is denied, say so; never disable",
  "the sandbox, change its configuration, or add bypass flags.",
].join("\n");

/**
 * The dashboard URL a coding agent reads carries no access capability (only the browser `rerail manage` opens gets
 * it), so it shows the dashboard only in a browser connected to Rerail since the daemon last started, which makes a new
 * capability at every start. Said wherever an agent relays it, so nobody copies it into another browser, or keeps it
 * across a restart, expecting the same page.
 */
const OTHER_BROWSER = "The URL shows the dashboard only in a browser connected to Rerail since its daemon last started. For another browser, run `rerail manage` in a terminal.";

function runOne(command: string, lead: string, shell: Shell): string {
  return [lead, "", "Run exactly this and report its output verbatim:", "", commandFence(shell), command, "```", "", REPORT_VERBATIM].join("\n");
}

/**
 * `/rerail-start`: where the repo is not set up, `start` prints set-up's next question; the agent relays it and runs the
 * answer's command. `--relay` keeps set-up in the agent lane even where the coding agent runs commands in a terminal, and
 * every answer command set-up prints carries it.
 */
function startBody(cli: string, setupLauncher: string, shell: Shell): CommandBody {
  const start = `${cli} start ${SETUP_FLAGS.relay}${shell === "powershell" ? ` ${SETUP_FLAGS.powershell}` : ""}`;
  return {
    text: [
      "Start Rerail in this checkout and the worktrees inside it, setting the repo up the first time.",
      "",
      "Run exactly this:",
      "",
      commandFence(shell),
      start,
      "```",
      "",
      "If the output asks a set-up question, relay it to the person as written and wait for their reply. Do not choose for them.",
      "When they answer, run only the one command the output gives for that answer, exactly as printed, then do the same with",
      "its output. Repeat until set-up stops asking, then report the last output verbatim.",
      "",
      "Do not run anything else. If a command fails, show the error and stop.",
    ].join("\n"),
    allowed: [start, `${setupLauncher} setup ${SETUP_FLAGS.relay} *`, `rerail setup ${SETUP_FLAGS.relay} *`],
  };
}

/**
 * How each agent's command names its session to the launcher, as `rerail session` and `rerail stop` take it. Claude Code
 * substitutes `${CLAUDE_SESSION_ID}` in command files (the quotes keep it one shell word); the launcher reads Codex's
 * thread from `CODEX_THREAD_ID`; Cursor names only itself.
 */
const SESSION_ARGUMENTS: Record<CommandFileAgent, string> = {
  "claude-code": " claude-code '${CLAUDE_SESSION_ID}'",
  cursor: " cursor",
  codex: "",
};

const CODEX_IDENTITY = "\n\nThe launcher reads this session's identity from `CODEX_THREAD_ID`; never pick another or the newest session.";

/** `/rerail` and its alias `/rerail-help`: the L1 summary for this session (or this repo, where the agent cannot name its session). */
function overviewBody(agent: CommandFileAgent, cli: string, shell: Shell): CommandBody {
  const command = `${cli} session${SESSION_ARGUMENTS[agent]}`;
  return {
    text: `${runOne(command, "Show what Rerail is doing here, and every Rerail command.", shell)}${agent === "codex" ? CODEX_IDENTITY : ""}`,
    allowed: [`${cli} session claude-code *`],
  };
}

/**
 * `/rerail-stop`: the coding agent goes along so the reply uses its command sigil, with its session where it can name
 * one, so the reply names the rules that steered it (design N9). Codex names its host and the launcher reads the thread
 * from `CODEX_THREAD_ID`; Cursor cannot name its session, and its sigil is the default, so it stops without either.
 */
function stopBody(agent: CommandFileAgent, cli: string, shell: Shell): CommandBody {
  const command = `${cli} stop${agent === "cursor" ? "" : agent === "codex" ? " codex" : SESSION_ARGUMENTS[agent]}`;
  const lead = "Stop Rerail in this checkout and the worktrees inside it. Rules and history are kept.";
  return {
    text: `${runOne(command, lead, shell)}${agent === "codex" ? CODEX_IDENTITY : ""}`,
    allowed: [`${cli} stop claude-code *`],
  };
}

/** `/rerail-manage`: read the URL first, so opening is the only step that launches anything. */
function dashboardBody(agent: CommandFileAgent, cli: string, shell: Shell): CommandBody {
  if (agent === "codex") {
    return { text: `${runOne(`${cli} manage`, "Open the Rerail dashboard for this repo in the browser.", shell)}\n\nAfter its output, add: ${OTHER_BROWSER}`, allowed: [] };
  }
  return {
    text: [
      "Open the Rerail dashboard for this repo.",
      "",
      "Get the URL without opening anything. Run exactly this and read the URL from its output:",
      "",
      commandFence(shell),
      `${cli} manage --print`,
      "```",
      "",
      "If the command fails, show the error and stop.",
      "",
      "Then open it with the launcher, which has Rerail's daemon open the page with the one-time access code a browser needs; that code never appears in this output. Run exactly this:",
      "",
      commandFence(shell),
      `${cli} manage`,
      "```",
      "",
      agent === "claude-code"
        ? "Under Orca (`ORCA_TAB_ID` set) the page opens as a tab in the Orca window, else in the desktop browser."
        : "The page opens in the desktop browser. Do not open the URL in a built-in browser: without the code it shows only Rerail's access page.",
      "",
      "Relay exactly what that command printed, word for word: where the page opened, or why no browser opened and how to open it. Then add:",
      "",
      OTHER_BROWSER,
      "",
      "Do not run anything else.",
    ].join("\n"),
    allowed: [`${cli} manage --print`, `${cli} manage`],
  };
}

type BodyBuilder = (agent: CommandFileAgent, context: AgentCommandContext) => CommandBody;

/** How a command's instructions name the words typed after it: Claude Code substitutes them, the others read them. */
const typedWords = (agent: CommandFileAgent, name: RerailCommandName): string => agent === "claude-code" ? "\"$ARGUMENTS\""
  : `the words the person typed after ${ADAPTER_CAPABILITIES[agent].commandSigil}${name}`;

function createBody(agent: CommandFileAgent, { cli, packageRoot, shell }: AgentCommandContext): CommandBody {
  return {
    text: createRuleInstructions({ cli, packageRoot, request: typedWords(agent, "rerail-create"), shell }),
    // `rules export --output` writes any path, so Claude Code asks before it runs. `rules evidence`, `rules show` and
    // `rules test` only read; `rules add` changes a rule kept on this computer or makes an edited copy of a By Rerail
    // rule, which runs at once (a copy turns its original off), and is pre-approved as the risk the threat model accepts
    // (T1); it refuses a new rule, which the agent writes as a file in `.rerail/rules/`. `rules import` replaces the person's rules and is
    // refused in a coding agent's session, so it is not listed.
    allowed: [`${cli} rules evidence *`, `${cli} rules show *`, `${cli} rules test *`, `${cli} rules add *`],
  };
}

/** Every command's body; the `Record` makes a command without one a type error. */
const COMMAND_BODIES: Record<RerailCommandName, BodyBuilder> = {
  "rerail": (agent, { cli, shell }) => overviewBody(agent, cli, shell),
  "rerail-help": (agent, { cli, shell }) => overviewBody(agent, cli, shell),
  "rerail-manage": (agent, { cli, shell }) => dashboardBody(agent, cli, shell),
  "rerail-create": createBody,
  "rerail-start": (_agent, { cli, setupLauncher, shell }) => startBody(cli, setupLauncher, shell),
  "rerail-stop": (agent, { cli, shell }) => stopBody(agent, cli, shell),
  "rerail-update": (_agent, { cli, shell }) => ({
    text: runOne(`${cli} update`, "Update Rerail to the newest version.", shell) + "\n\nAfterwards, tell the person that new sessions use the new version.",
    allowed: [`${cli} update`],
  }),
  // The removal itself is left out of `allowed`, so Claude Code asks the person once more before running it.
  "rerail-uninstall": (agent, { cli, shell }) => ({
    text: uninstallInstructions(cli, ADAPTER_CAPABILITIES[agent].commandSigil, shell),
    allowed: [`${cli} install --remove --dry-run`, `${cli} install --remove --delete-data --dry-run`, `${cli} stop`],
  }),
  // The demo file's write and fix still go through the coding agent's own edit permission.
  "rerail-show-me": (agent, { cli, shell }) => ({
    text: showMeInstructions({ cli, sigil: ADAPTER_CAPABILITIES[agent].commandSigil, shell }),
    allowed: [`${cli} show-me --json`, `${cli} show-me --cleanup`],
  }),
  // `--output` writes any path and `rules add` changes a rule, so both are left out; reading and editing the bundle, and
  // filing or commenting on an issue, go through the agent's own permissions.
  "rerail-bug-report": (agent, { cli, packageRoot, shell }) => ({
    text: bugReportInstructions({ cli, packageRoot, request: typedWords(agent, "rerail-bug-report"), shell }),
    allowed: [`${cli} support-bundle --json`, `${cli} support-bundle --json --session *`, `${cli} update check`, `${cli} version`, `${cli} rules test *`],
  }),
};

function command(name: RerailCommandName): RerailCommand {
  const found = RERAIL_COMMANDS.find(entry => entry.name === name);
  if (found === undefined) throw new Error(`Unknown Rerail command: ${name}`);
  return found;
}

/**
 * The file a coding agent reads for `name`. Claude Code takes front matter (`description`, `allowed-tools`);
 * Cursor shows the first line as the description; Codex skills need `name` and `description` front matter.
 */
export function commandFileText(agent: CommandFileAgent, name: RerailCommandName, context: CommandFileContext): string {
  const { description } = command(name);
  const powershellCli = ADAPTER_CAPABILITIES[agent].windowsCommandShell === "powershell" ? context.powershellCli : undefined;
  const body = COMMAND_BODIES[name](agent, powershellCli === undefined ? { ...context, shell: "posix" } : { ...context, cli: powershellCli, shell: "powershell" });
  if (agent === "cursor") return `${description}.\n\n${body.text}\n`;
  if (agent === "codex") {
    const text = `${body.text}\n\n${CODEX_APPROVAL}`;
    return ["---", `name: ${name}`, `description: ${description}.`, "---", "", text, "", MANAGED_SKILL_MARKER, ""].join("\n");
  }
  const allowed = body.allowed.map(invocation => `Bash(${invocation})`).join(", ");
  return [
    "---",
    `description: ${description}`,
    ...(allowed === "" ? [] : [`allowed-tools: ${allowed}`]),
    "---",
    "",
    body.text,
    "",
  ].join("\n");
}
