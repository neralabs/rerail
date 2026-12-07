/**
 * Removes what must never leave a sandbox from the text the review data holds: the dashboard's access token and any
 * one-time code (as `***`), every link to the local dashboard (it carries a code, a checkout path or both), and the
 * sandbox's own paths, which hold the person's home folder when run on a laptop.
 */

export interface Redaction {
  /** Values to blank wherever they appear: the access token, one-time codes. Empty and short values are ignored. */
  secrets: string[];
  /** Paths to name by a placeholder (`<sandbox>`, `~`, `<repo>`); the longest is replaced first. */
  paths: Array<{ path: string; as: string }>;
}

/** A secret shorter than this would blank ordinary words; no token or code Rerail issues is. */
const SHORTEST_SECRET = 6;

/** A link to a daemon on this computer, up to the first space, quote or bracket. */
const LOCAL_LINK = /https?:\/\/(?:127\.0\.0\.1|localhost|\[::1\])(?::\d+)?(?:[/?#][^\s"'<>)\]]*)?/gu;

/**
 * Each way `path` can be written: as given, with either separator, and with its backslashes doubled, as in the JSON a
 * hook answers with (`C:\\Users\\…`).
 */
function spellingsOf(path: string): string[] {
  const backslashed = path.replaceAll("/", "\\");
  return [path, path.replaceAll("\\", "/"), backslashed, backslashed.replaceAll("\\", "\\\\")];
}

/** `text` as a pattern matching it whatever its case: Windows paths are, and a redaction may blank too much, never too little. */
const anyCase = (text: string): RegExp => new RegExp(text.replace(/[.*+?^${}()|[\]\\]/gu, "\\$&"), "giu");

export function redactText(text: string, redaction: Redaction): string {
  let out = text.replace(LOCAL_LINK, "[dashboard link]");
  for (const secret of redaction.secrets) if (secret.length >= SHORTEST_SECRET) out = out.replaceAll(secret, "***");
  const paths = redaction.paths.flatMap(({ path, as }) => spellingsOf(path).map((spelling) => ({ spelling, as })));
  for (const { spelling, as } of paths.filter(({ spelling }) => spelling !== "").sort((a, b) => b.spelling.length - a.spelling.length)) out = out.replace(anyCase(spelling), () => as);
  return out;
}
