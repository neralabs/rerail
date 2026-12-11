/** Text and time formatting shared by every render module. Pure functions only. */
import { madeButUnconfirmed } from "./api.js";

const DAY = 86_400_000;

export const fmt = n => Number(n).toLocaleString("en-US");
export const plural = (n, one, many = `${one}s`) => (n === 1 ? one : many);
export const collapse = s => String(s ?? "").replace(/\s+/g, " ").trim();
/** "Claude Code", "Claude Code and Cursor", "Claude Code, Codex and Cursor". */
export const andList = names => (names.length <= 1 ? names[0] ?? "" : `${names.slice(0, -1).join(", ")} and ${names.at(-1)}`);
/** A failure toast: what did not happen, then the error as a sentence. "Couldn’t add Python. The daemon did not answer within 30 s." */
export function failed(what, error) {
  const why = collapse(error?.message ?? error);
  if (why === "") return `${what}.`;
  const sentence = `${why[0].toUpperCase()}${why.slice(1)}${/[\p{L}\p{N})]$/u.test(why) ? "." : ""}`;
  // A change made but not confirmed on the disk (`madeButUnconfirmed`) did not fail: its words are the toast.
  return madeButUnconfirmed(error) ? sentence : `${what}. ${sentence}`;
}

/** Local-midnight epoch for the day containing `t`. */
export function startOfDay(t = Date.now()) {
  const d = new Date(t);
  d.setHours(0, 0, 0, 0);
  return d.getTime();
}

/** Whole local days between `t` and now; 0 is today. */
export const daysAgo = t => Math.max(0, Math.round((startOfDay() - startOfDay(t)) / DAY));

export const dayLabel = d => {
  if (d === 0) return "Today";
  if (d === 1) return "Yesterday";
  if (d < 7) return `${d} days ago`;
  if (d < 30) return `${Math.floor(d / 7)} week${d < 14 ? "" : "s"} ago`;
  return "Older";
};

/** "today" / "yesterday" / "3 days ago" / "2 weeks ago", as a row's "last re-rail" reads. */
export const whenLabel = t => {
  const d = daysAgo(t);
  if (d === 0) return "today";
  if (d === 1) return "yesterday";
  if (d < 14) return `${d} days ago`;
  return `${Math.floor(d / 7)} weeks ago`;
};

/** Relative minutes → "4m ago", "3h ago", "2d ago". */
export const ago = t => {
  const m = Math.max(0, Math.round((Date.now() - t) / 60_000));
  if (m < 60) return `${m}m ago`;
  if (m < 1440) return `${Math.round(m / 60)}h ago`;
  return `${Math.round(m / 1440)}d ago`;
};

export const clock = t => new Date(t).toLocaleTimeString(undefined, { hour: "2-digit", minute: "2-digit" });
export const clockSeconds = t => new Date(t).toLocaleTimeString(undefined, { hour: "2-digit", minute: "2-digit", second: "2-digit" });
export const stamp = t => new Date(t).toLocaleString(undefined, { dateStyle: "medium", timeStyle: "short" });
/** "9:02 AM": a list row's end on its start's day. */
export const shortClock = t => new Date(t).toLocaleTimeString(undefined, { hour: "numeric", minute: "2-digit" });
/** "Dec 3, 9:02 AM", with the year only when it is not `now`'s: a list row's start or end. */
export const shortStamp = (t, now = Date.now()) => new Date(t).toLocaleString(undefined, {
  month: "short", day: "numeric", hour: "numeric", minute: "2-digit",
  ...(new Date(t).getFullYear() === new Date(now).getFullYear() ? {} : { year: "numeric" }),
});

/** "45m", "2h 10m", "3d 4h". */
export function duration(ms) {
  const m = Math.max(0, Math.round(ms / 60_000));
  if (m < 60) return `${m}m`;
  const h = Math.floor(m / 60);
  if (h < 24) return `${h}h ${m % 60}m`;
  return `${Math.floor(h / 24)}d ${h % 24}h`;
}

/** Keep the tail of a long path so the file name stays readable. */
export const shortPath = t => {
  if (!/\//.test(t) || /\s/.test(t) || t.length <= 44) return t;
  return `…/${t.split("/").slice(-2).join("/")}`;
};

export const truncate = (s, n) => (s.length > n ? `${s.slice(0, n - 1)}…` : s);

/** "aaaa-…-29b2d96d" → the harness prefix plus the id tail, as the session list reads. */
const HOST_PREFIX = { "claude-code": "claude", cursor: "cursor", codex: "codex", omp: "omp", pi: "pi" };
export const shortSessionId = (id, host) => {
  const tail = id.includes("-") ? id.split("-").pop().slice(0, 8) : id.slice(0, 8);
  return `${HOST_PREFIX[host] ?? "session"}-${tail}`;
};

/** A shared violation's agent, for its open-session button: its session, and a subagent's id where one made the claim. */
const claimantOwner = c => ({
  session: c.sessionId,
  label: c.agentId === undefined ? shortSessionId(c.sessionId, c.host) : `${shortSessionId(c.sessionId, c.host)} · ${c.agentId.slice(0, 8)}`,
  title: "Open this session",
});

/**
 * What a shared violation (attribution `tie`) is, naming its agents (`claimants`): edits from more than one agent were in
 * the change it was found in, so it counts in each one's session and once in the rule's figures. Whether its
 * steer reached an agent is its outcome, not this.
 */
export function sharedTitle(x) {
  const names = (x.claimants ?? []).map(c => claimantOwner(c).label);
  // Sessions of other repositories that shared it (`claimantsElsewhere`) are theirs to show: named by how many only.
  const elsewhere = x.claimantsElsewhere ?? 0;
  if (elsewhere === 0) return `Shared: edits from ${listed(names)} were in this change, so it counts in each one’s session and once in the rule’s figures.`;
  const others = elsewhere === 1 ? "a session of another repository" : `${elsewhere} sessions of other repositories`;
  const here = names.length === 0 ? "in none of this repository’s sessions," : `in this repository’s ${plural(names.length, "session")}`;
  return `Shared: edits from ${listed([...names, others])} were in this change. Here it counts ${here} and once in the rule’s figures.`;
}

/** "a", "a and b", "a, b and c"; "more than one agent" for none. */
function listed(names) {
  if (names.length === 0) return "more than one agent";
  return names.length === 1 ? names[0] : `${names.slice(0, -1).join(", ")} and ${names.at(-1)}`;
}

/**
 * What a session's shared count is (`sharedViolations`): violations found in a change another session's edits were in too,
 * which count in each such session, so sessions' counts can add up to more than the repository's.
 */
export const SHARED_COUNT_TITLE = "Found in a change that another session’s edits were in too: they count in that session as well, and once in the repository’s totals.";

/** Why an unattributed violation was told to no one: no coding agent's edit explains its change. */
export const UNATTRIBUTED_TITLE = "No coding agent’s edit explains this change (a person, a script or git may have made it), so no agent was told. It counts in the rule’s figures once, as any violation.";

/**
 * Where an unattributed violation's change came from, as its row's `origin` names it (#1617): Git, with its command
 * where Rerail could tell; else unattributed, for a change nothing explains, or one recorded before Rerail kept origins.
 */
export function unattributedSource(x) {
  if (x.origin !== "git") return "unattributed";
  return x.gitOperation ? `git ${x.gitOperation}` : "git";
}

/**
 * Who a violation is credited to, for its open-session button: its session; no session for an unattributed violation
 * (no agent made its change, so no one was steered); a shared violation's agents (`claimants`, each its own button, the session
 * named by its coding agent where the record gives `host`); or, from before attribution, the repository, whose own
 * audit recorded a change in another worktree that no session made. `session` null: nothing to open.
 */
export function violationOwner(x) {
  if (x.attribution === "unattributed") {
    return { session: null, label: `No session · ${unattributedSource(x)}`, title: UNATTRIBUTED_TITLE, claimants: [] };
  }
  if (x.attribution === "tie") {
    return { session: null, label: "Shared", title: sharedTitle(x), claimants: (x.claimants ?? []).map(claimantOwner) };
  }
  return x.sessionId === null
    ? { session: null, label: "No session", title: "Found in another worktree; no session made this change", claimants: [] }
    : { session: x.sessionId, label: shortSessionId(x.sessionId, x.host), title: "Open this session", claimants: [] };
}

/**
 * The checkout or worktree a violation's check ran in (`checkout`), named by its folder, with its full path to hover:
 * two checkouts of a repository can hold the same file at the same line. Null for a check that is not recorded.
 */
export function checkoutOf(x) {
  const path = x.checkout;
  if (!path) return null;
  const name = path.replace(/[\\/]+$/u, "").split(/[\\/]/u).pop() || path;
  return { name, label: `in ${name}`, title: `Checked in ${path}` };
}

export const HOST_NAME = { "claude-code": "Claude Code", codex: "Codex", cursor: "Cursor", omp: "OMP", pi: "Pi" };
