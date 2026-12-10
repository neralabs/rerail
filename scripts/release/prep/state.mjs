// The state a release-prep run records (docs/release.md, "Release pull request"): the markers and notes of the status
// comment Reviewer's bot keeps on the Release pull request, which the export step hands Reviewer's task workflow in
// result.json (runResult), and the status text it opens with (statusText). Pure: export.mjs reads the run's files and
// git, and decides with these.
import semver from "semver";
import { carriedEntriesMark, HAND_EDIT_NOTE, readWatermark } from "./rules.mjs";

/** The kinds of run that check every entry since the stable release. */
export const ENTRY_PASSES = ["full", "entries"];

/** The command that checks every entry since the stable release again, with what merged since the last run. */
const ENTRIES_COMMAND = "run `gh workflow run release-prep.yml -f entries=true` before merging.";

/**
 * The status comment's entries line: how far the entries-checked marker `checked` (`entriesChecked`, null: none) is
 * behind the run's `watermark`, with `behind`, the relevant pull requests merged since the marker as the plan step
 * counted them (`behindShown`; null: no count for this watermark, and the line names none). With none behind, every
 * entry is as checked as at the watermark: what merged since could change none of them.
 */
export function entriesLine({ checked, watermark, behind }) {
  if (checked === null) return `- No run has checked every entry since the stable release; ${ENTRIES_COMMAND}`;
  if (checked === watermark || behind === 0) return "- Every entry was checked through this commit.";
  if (behind === null) return `- Every entry was last checked through ${checked.slice(0, 10)}; ${ENTRIES_COMMAND}`;
  const merged = behind === 1 ? "1 pull request" : `${behind} pull requests`;
  return `- Every entry was last checked through ${checked.slice(0, 10)} (${merged} merged since that could change one); ${ENTRIES_COMMAND}`;
}

/**
 * The commit the entries-checked marker names after a run of `kind` that kept an edit set at `watermark`: that
 * watermark when the run, a full pass or an entries run, checked every entry (`complete`, as the export step found)
 * through the plan step's own `agentWatermark`, never one it did not check; else the marker the `previous` status
 * comment carries (null: none), while that comment's stable mark is the `stable` this run records (the entries since a
 * new stable release were never all checked) and the marker is on the way to `watermark` (`isAncestor(a, b)`: `a` is
 * `b` or an ancestor of it).
 */
export function entriesChecked({ kind, watermark, agentWatermark, previous, stable, isAncestor, complete }) {
  if (ENTRY_PASSES.includes(kind) && complete && watermark === agentWatermark) return watermark;
  return carriedEntriesMark(previous, { stable, watermark, isAncestor });
}

/**
 * The count of relevant pull requests behind the entries-checked marker the status comment shows for a run that records
 * `watermark`: the plan step's (`entriesBehind`) when it counted to that watermark, else null (none counted, or a run
 * that kept the recorded watermark). Display only: nothing counts them again.
 */
export const behindShown = ({ entriesBehind, watermark: agentWatermark }, watermark) => (entriesBehind && agentWatermark === watermark ? Number(entriesBehind) : null);

/**
 * The watermark the status comment records for a run that keeps an edit set at `watermark`, the one it checked through
 * (the Release commit's parent), as `{ watermark, notes }`, or `{ none }` saying why it records none. With every pull
 * request the run was to check fully checked (`prsComplete`: "true"; "" on a run that checks none; undefined in a
 * local run), `watermark`. When it is "false", the `previous` watermark the status comment records (null: none), so the
 * next run checks those pull requests again, with a note among `notes` saying so for this run only. That needs a
 * recorded watermark on the way to `watermark` (`isAncestor(a, b)`: `a` is `b` or an ancestor of it): with none, the
 * plan step listed no pull request to check, so "false" is inconsistent, and nothing is recorded.
 */
export function recordedWatermark({ watermark, previous, prsComplete, isAncestor }) {
  if (prsComplete !== "false") return { watermark, notes: [] };
  if (previous === null || !isAncestor(previous, watermark)) return { none: "the agent job says a pull request was not fully checked, but the status comment records no watermark on the way to this one to keep" };
  return { watermark: previous, notes: [`- Some pull requests merged since ${previous.slice(0, 10)} were not fully checked; the next run checks them again.`] };
}

/**
 * The entries line of a run that records `through` (`entriesLine`): counted (`behindShown`) only when `through` is the
 * plan's `watermark`, the Release commit's parent; a recorded watermark kept behind it names no count and never says
 * "this commit".
 */
function entriesNote({ watermark, entriesBehind }, through, checked) {
  const at = through === watermark ? through : null;
  return entriesLine({ checked, watermark: at, behind: at === null ? null : behindShown({ entriesBehind, watermark }, through) });
}

/** `items` as an English list: `a`, `a and b`, `a, b and c`. */
const listed = (items) => (items.length < 2 ? items.join("") : `${items.slice(0, -1).join(", ")} and ${items.at(-1)}`);

/**
 * The note for the stored edits the plan step dropped once `stable` became the stable release (`dropped`, the plan's
 * `droppedPublished`: `{ path, versions }` each, the versions of the published sections an edit changed), or none. Only
 * versions are shown, newest first: the plan step read them from the Release commit's headings.
 */
export function droppedPublishedNotes(dropped, stable) {
  const edits = Array.isArray(dropped) ? dropped.filter((entry) => Array.isArray(entry?.versions)) : [];
  if (edits.length === 0) return [];
  const versions = [...new Set(edits.flatMap(({ versions }) => versions).filter((version) => typeof version === "string" && semver.valid(version) === version))].sort(semver.rcompare);
  const count = edits.length === 1 ? "the stored edit" : `the ${edits.length} stored edits`;
  const sections = versions.length === 0 ? "published sections" : versions.length === 1 ? `${versions[0]}'s section` : `the sections of ${listed(versions)}`;
  return [`- ${stable} is now the stable release, so ${count} to ${sections} of \`CHANGELOG.md\` ${edits.length === 1 ? "was" : "were"} dropped: those notes are published.`];
}

/**
 * result.json of a run that keeps an edit set (Reviewer's docs/task.md, "Export command"), from the export folder's
 * `plan` (plan.mjs: `kind`, `watermark`, `stable`, `pull`, `since`, `previousBody`, the status comment it read, and
 * `entriesBehind`), whether the run checked every entry (`entriesComplete`) and every pull request (`prsComplete`:
 * "true", "false", or "" on a run that checks none). `state` records the watermark `recordedWatermark` keeps, npm's
 * stable release, the entries-checked marker (`entriesChecked`; "" with none, which removes it) and the open pull
 * request; `notes`, which hold for this run only, are the entries line, `recordedWatermark`'s notes and the note for
 * the stored edits the plan step dropped from published sections (droppedPublishedNotes). The previous
 * watermark is the plan's `since` ("": none), the comment's watermark when it is on the way and a local run's
 * RELEASE_PREP_SINCE, which reads no comment; else the comment's, which `recordedWatermark` finds off the way. Throws
 * with `recordedWatermark`'s reason when it records none, so nothing reaches the push job.
 */
export function runResult({ plan, entriesComplete, prsComplete, isAncestor }) {
  const { kind, watermark, stable, pull, since = "", previousBody = null, droppedPublished = [] } = plan;
  const recorded = recordedWatermark({ watermark, previous: since || readWatermark(previousBody ?? ""), prsComplete, isAncestor });
  if (recorded.none !== undefined) throw new Error(`release prep: ${recorded.none}; nothing was exported`);
  const checked = entriesChecked({ kind, watermark: recorded.watermark, agentWatermark: watermark, previous: previousBody, stable, isAncestor, complete: entriesComplete });
  return { state: { through: recorded.watermark, stable, "entries-checked": checked ?? "", pr: String(pull) }, notes: [entriesNote(plan, recorded.watermark, checked), ...recorded.notes, ...droppedPublishedNotes(droppedPublished, stable)] };
}

/**
 * The status text a run keeps (status.md): the hand-edit note and a blank line, then the run's `status` without any
 * line of the note it already holds (a reproduce run's previous status does), from its first line that holds anything.
 * It stays the model's text as written: Reviewer's push job makes it inert before it reaches the comment
 * (neralabs/reviewer poster/src/task-state.ts, commentBody: sanitizeModelText escapes `<`, `<!--` and HTML, breaks `@`
 * mentions and images), so it can neither plant a state marker nor notify anyone.
 */
export function statusText(status) {
  const body = status
    .split("\n")
    .filter((line) => line.trim() !== HAND_EDIT_NOTE)
    .join("\n")
    .replace(/^\n+/u, "");
  return `${HAND_EDIT_NOTE}\n\n${body}`;
}
