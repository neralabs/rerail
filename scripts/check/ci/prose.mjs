// Whether a pull request changes prose alone: pending changesets (.changeset/*.md) and changelog entries
// (.changelog/*.md), the Markdown at the repository's root, and docs/'s Markdown less the rule syntax's (docs/rule-syntax/,
// an input of the engine and the translation suite: ci.yml's rust and translations filters). Prose changes no code: it
// is read as text, checks out as the same LF bytes on every platform (.gitattributes), and check-windows-paths.mjs (the
// lint job) keeps its file names valid on Windows. So it changes nothing a Windows run tests that a Linux run does not,
// and nothing a pack is validated or packed from. ci.yml's select-tests (test-selection.mjs) reads it: a prose-only
// change gets no Windows shard, and the Linux unit job still runs every test the selection finds reading it.
// Markdown elsewhere is not prose here: the packs', skills', hooks' and plugins' ship in packages, and the fixtures'
// and conformance's are test inputs, some pinned byte for byte (.gitattributes). An empty list is not prose-only: a
// listing that came back empty runs everything.

/** Whether `path` (repository-relative, `/`-separated) is prose. */
export function isProse(path) {
  if (!path.endsWith(".md")) return false;
  const [top, ...rest] = path.split("/");
  if (rest.length === 0) return true;
  if (top === ".changeset" || top === ".changelog") return rest.length === 1;
  return top === "docs" && rest[0] !== "rule-syntax";
}

/** Whether every one of `changed`, a non-empty list, is prose. */
export function proseOnly(changed) {
  return changed.length > 0 && changed.every(isProse);
}
