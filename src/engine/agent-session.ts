/**
 * Whether a CLI command runs in a coding agent's session, read from the variable each coding agent sets for the commands
 * its shell tool runs. `rules import`, which replaces the person's rules, is a person's, as the API's is for an MCP
 * caller, and is refused from an agent session; there `rules add` changes only the repository the agent runs in, and
 * `packs add` no other set-up repository.
 *
 * It holds a coding agent to the path it is given, as the API's check does. It is no boundary: the agent runs as the
 * person, and can unset a variable before it runs a command. OMP sets none of these for its shell, so Rerail's OMP
 * extension sets {@link OMP_AGENT_VARIABLE} in OMP's process, whose shell tool inherits it ({@link markAgentShell}).
 */

/** The variable Rerail's OMP extension sets for OMP's shell tool, which OMP sets none of its own for. */
export const OMP_AGENT_VARIABLE = "OMP_CODING_AGENT";
/** The variable Pi sets for its shell tool; Rerail's Pi extension sets it too, where the Pi it runs in did not. */
export const PI_AGENT_VARIABLE = "PI_CODING_AGENT";

/** Each variable a coding agent sets in its shell, and the agent it names; a non-empty value counts. */
const MARKERS: ReadonlyArray<readonly [variable: string, agent: string]> = [
  ["CLAUDECODE", "Claude Code"],
  ["CODEX_THREAD_ID", "Codex"],
  ["CURSOR_AGENT", "Cursor"],
  [PI_AGENT_VARIABLE, "Pi"],
  [OMP_AGENT_VARIABLE, "OMP"],
  // The variable several coding agents set as well, Claude Code and Pi among them.
  ["AI_AGENT", "a coding agent"],
];

/** Every variable that marks a coding agent's session, for a test to clear. */
export const AGENT_SESSION_VARIABLES: readonly string[] = MARKERS.map(([variable]) => variable);

/**
 * Marks `env`, the environment of a host's own process whose shell tool inherits it, as a coding agent's session with
 * `variable`, unless it is marked already: a command the agent runs there is then the agent's, not the person's.
 */
export function markAgentShell(env: NodeJS.ProcessEnv, variable: string): void {
  if ((env[variable] ?? "") === "") env[variable] = "1";
}

/**
 * `env` without the variables that mark a coding agent's session: for a command the person runs through a host's own
 * slash command (OMP's and Pi's `/rerail-start`), which the host's process runs, not its agent's shell.
 */
export function withoutAgentMarkers(env: NodeJS.ProcessEnv): NodeJS.ProcessEnv {
  return Object.fromEntries(Object.entries(env).filter(([variable]) => !AGENT_SESSION_VARIABLES.includes(variable)));
}

/** The coding agent a command runs for, and the variable that says so. */
export interface AgentSession {
  readonly agent: string;
  readonly variable: string;
}

/** The coding agent whose session runs this command, from `env`; undefined in a person's own terminal. */
export function agentSession(env: NodeJS.ProcessEnv = process.env): AgentSession | undefined {
  const found = MARKERS.find(([variable]) => (env[variable] ?? "") !== "");
  return found === undefined ? undefined : { agent: found[1], variable: found[0] };
}

/** Why a person's command is refused in `session`: who runs it, and what tells. */
export function agentRunsText(command: string, session: AgentSession): string {
  return `${command} is a person's, and ${session.agent} runs this command (${session.variable} is set)`;
}
