import { rerailCommandList } from "./rerail-commands.js";
import type { CommandSigil } from "../engine/adapter-contract.js";
import { databaseDamageLine, DATABASE_RECOVERY_ADVICE } from "../engine/storage/damage/database-damage.js";
import type { SessionPresentation, SummaryState } from "../presentation/session-presentation.js";

export interface RerailSummaryInput {
  /**
   * A file SQLite reported damaged: reported instead of a missing daemon, since a daemon's read failed on it, or, where
   * no daemon runs (`noDaemon`), after the lines that say how to start one.
   */
  damagedFile?: string | undefined;
  noDaemon?: true;
  /** This session's presentation, read on demand; null where the coding agent cannot name its session (Cursor). */
  presentation: SessionPresentation | null;
  /** The repository's state when there is no session presentation; ignored otherwise. */
  repositoryState: SummaryState;
  /**
   * False where a coding agent's session recorded this checkout and no person accepted it, which reads as not set up;
   * the session presentation's own `accepted` decides when there is one.
   */
  accepted?: false;
  /**
   * True where this host's `/rerail-start` runs as the person, not as the coding agent (Rerail's OMP and Pi extension), so
   * it accepts a checkout no person accepted.
   */
  startAccepts?: true;
  /** Rules on in this repository, for the no-session form. */
  ruleCount: number | null;
  /** The dashboard's rules page, when a daemon answers. */
  rulesUrl: string | null;
  repositoryName: string;
  sigil: CommandSigil;
}

const plural = (count: number, noun: string): string => `${count} ${noun}${count === 1 ? "" : "s"}`;

function missingSummary({ damagedFile, noDaemon }: RerailSummaryInput): readonly string[] {
  if (damagedFile === undefined) return NOT_RUNNING;
  const damage = [databaseDamageLine(damagedFile), `  ${DATABASE_RECOVERY_ADVICE}`];
  return noDaemon === true ? [...NOT_RUNNING, ...damage] : damage;
}

const NOT_RUNNING: readonly string[] = ["✕ Rerail is not running.", "  Start it with `rerail daemon start` in a terminal."];

/** The daemon runs but gave no answer in time: starting it cannot help, and `rerail status` says more if it stays so. */
const NOT_ANSWERING: readonly string[] = [
  "● Rerail is running, but its daemon did not answer in time.",
  "  Ask again in a moment; if it keeps happening, run `rerail status` in a terminal.",
];

const notOnLines = ({ repositoryName, sigil }: RerailSummaryInput): string[] =>
  [`○ Rerail is not on in ${repositoryName}.`, `  Start it with ${sigil}rerail-start.`];

/**
 * A checkout no person accepted reads as not set up. In Claude Code, Cursor and Codex, `/rerail-start` runs in the
 * agent's session and cannot accept it (`refuseUnacceptedForAgent`), so only `rerail start` in the person's own terminal
 * is named; where the host's `/rerail-start` runs as the person (`startAccepts`), it is named first.
 */
const notSetUpLines = (input: RerailSummaryInput): string[] => {
  const { repositoryName, sigil } = input;
  if ((input.presentation === null ? input.accepted : input.presentation.accepted) === false) {
    return [
      `○ Rerail is on in ${repositoryName}, but no rules are checked: a coding agent's session recorded this checkout, and no person accepted it.`,
      input.startAccepts === true
        ? `  Accept it with ${sigil}rerail-start, or \`rerail start\` here in a terminal of your own.`
        : "  Accept it with `rerail start` here, in a terminal of your own.",
    ];
  }
  return [`○ Rerail is on in ${repositoryName}, which is not set up yet: no rules are checked.`, `  Set it up with ${sigil}rerail-start (rerail start).`];
};

const onLine = ({ repositoryName }: RerailSummaryInput): string => `● Rerail is on in this repo · ${repositoryName}`;

/**
 * The headline without a session (Cursor, or OMP/Pi where none is attached): from the repository's state. Every state
 * has its case, so a new one fails to compile until it has its lines.
 */
function repositoryHeadline(input: RerailSummaryInput): readonly string[] {
  switch (input.repositoryState) {
    case null:
      return missingSummary(input);
    case "not-answering":
      return NOT_ANSWERING;
    case "not-set-up":
      return notSetUpLines(input);
    case "stopped":
      return notOnLines(input);
    case "started":
      return startedLines(input);
  }
}

/**
 * A started repository whose daemon answered. With no session to show, the link is to the rules this repository runs
 * (design N8, Cursor).
 */
function startedLines(input: RerailSummaryInput): string[] {
  const { ruleCount, rulesUrl } = input;
  const lines = [onLine(input)];
  if (ruleCount !== null) lines.push(`  ${plural(ruleCount, "rule")}`);
  if (rulesUrl !== null) lines.push(`  Manage rules → ${rulesUrl}`);
  return lines;
}

function steeringText(steered: number | null): string {
  if (steered === null) return "steering unavailable";
  if (steered === 0) return "nothing steered yet in this session";
  return `steered ${steered}× in this session`;
}

function headline(input: RerailSummaryInput): readonly string[] {
  const { presentation } = input;
  if (presentation === null) return repositoryHeadline(input);
  switch (presentation.status) {
    case "not-on-here":
      return notOnLines(input);
    case "not-set-up":
      return notSetUpLines(input);
    case "not-running":
      return missingSummary(input);
    case "not-answering":
      return NOT_ANSWERING;
    case "starting":
      return [onLine(input), "  This session is not recorded yet; ask again after your next message."];
    case "unavailable":
      return [onLine(input), "  This session could not be read."];
    case "on": {
      const { rules, steered } = presentation.counts ?? { rules: null, steered: null };
      const coverage = rules === null ? "rules unavailable" : plural(rules, "rule");
      const lines = [onLine(input), `  ${coverage} · ${steeringText(steered)}`];
      for (const item of presentation.health ?? []) lines.push(`  ! ${item}`);
      if (presentation.url !== null) lines.push(`  See what it logged → ${presentation.url}`);
      return lines;
    }
  }
}

/** `/rerail` (design L1): what Rerail is doing here, then every command, one per line. */
export function renderRerailSummary(input: RerailSummaryInput): string {
  return [...headline(input), "", rerailCommandList(input.sigil)].join("\n");
}
