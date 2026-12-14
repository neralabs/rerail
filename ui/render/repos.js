/**
 * One repository Rerail knows (`GET /api/repositories`) as a choice: the top bar's repository menu and the page
 * that asks for a repository both list them this way. Choosing one is the common `pickrepo` action. Under the name:
 * whether it was set up, then its rule count (`repo-rules.js`), since set-up can record no rules. The menu also lists a
 * repository's checkouts (`GET /api/repository/checkouts`) under it; choosing one is the menu's `pickcheckout`.
 */
import { h, icon } from "../dom.js";
import { data, runningCount } from "../state.js";
import { repoRuleCounts } from "../repo-rule-counts.js";
import { repoLine } from "../repo-rules.js";
import { fmt, plural } from "../format.js";

/**
 * `{ total, on }` for repository `repo`: its own rules as last read (`loadRepoRuleCounts`), else for the repository
 * the page shows the rules it polled; `null` while unknown.
 */
export function repoCounts(repo) {
  const read = repoRuleCounts(repo.repositoryKey);
  if (read !== null) return read;
  const shown = data.loaded && repo.repositoryKey === data.repository?.repositoryKey;
  return shown ? { total: data.rules.size, on: runningCount() } : null;
}

/** How a repository not in the list gets there: the repository page's and the menu's one line. */
export const repoHint = () => ["Don’t see the repo you want? Type ", h("span.mono", null, "/rerail-start"), " in a session there."];

/** The line under the repository's name (`repoLine`), from the counts the page holds for it. */
export const repoMeta = repo => repoLine(repo, repoCounts(repo));

/**
 * A repository as an option: its glyph on the name's line, its line under the name, the check that marks the one the
 * page shows (`selected`; the menu shows it) and the arrow a row opens with (the page's list shows it).
 */
export function repoOption(repo, selected) {
  return h("button", { role: "option", "aria-selected": String(selected), "data-act": "pickrepo", "data-i": repo.repositoryKey, title: repo.repositoryKey },
    h("span.rglyph", null, icon("repo", 14)), h("b", null, repo.name), h("span.rline", null, repoMeta(repo)),
    h("span.rcheck", null, icon("check", 14)), h("span.rgo", null, icon("forward", 14)));
}

/** A path's last folder name, whichever separator it uses; the path itself when it has none. */
const folderName = path => path.split(/[\\/]/u).filter(Boolean).pop() ?? path;

/**
 * The rows of a repository's checkouts (`GET /api/repository/checkouts` `checkouts`, in its order): `label` the folder
 * name, `line` "main checkout · main · 2 rules only here" (a linked worktree says "worktree"; no branch outside Git, no
 * count without rules only it holds), `selected` for the checkout at `scopedCheckout`, the one the page is scoped to.
 */
export function checkoutRows(checkouts, scopedCheckout) {
  return checkouts.map(checkout => {
    const only = checkout.onlyHere.length;
    const words = [checkout.main ? "main checkout" : "worktree", checkout.branch, only > 0 ? `${fmt(only)} ${plural(only, "rule")} only here` : null];
    return {
      checkoutPath: checkout.checkoutPath,
      label: folderName(checkout.checkoutPath),
      line: words.filter(word => word !== null).join(" · "),
      selected: checkout.checkoutPath === scopedCheckout,
    };
  });
}

/** A checkout of repository `repositoryKey` as an option (`checkoutRows`'s `row`): its folder, its line, the check. */
export function checkoutOption(repositoryKey, row) {
  return h("button", { role: "option", "aria-selected": String(row.selected), "data-act": "pickcheckout", "data-i": row.checkoutPath, "data-repo": repositoryKey, title: row.checkoutPath },
    h("b", null, row.label), h("span.rline", null, row.line), h("span.rcheck", null, icon("check", 14)));
}
