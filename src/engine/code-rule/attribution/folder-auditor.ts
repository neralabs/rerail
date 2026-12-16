/**
 * The paths of a session opened in a folder inside its checkout (docs/attribution-registry.md, C5). The session reads
 * through its checkout's reader, whose paths are relative to the checkout's top folder; its auditor, its runtime and its
 * agent name the same files relative to the folder the session opened in. `FolderPaths` turns one into the other, and
 * `folderAuditor` gives the bridge an auditor that takes the reader's paths. A session opened at the top of its checkout
 * names its files as the reader does, and nothing is turned.
 */
import { isAbsolute, posix } from "node:path";
import type { CodeRuleAuditor, CodeRuleEdit, WalkView } from "../code-rule.js";

export class FolderPaths {
  /** The session's folder relative to the reader's (`/`-separated); empty while they are one folder. */
  #prefix = "";

  /** The session opened at `prefix` below its reader's folder (`/`-separated, empty for the folder itself). */
  place(prefix: string): void {
    this.#prefix = prefix === "." ? "" : prefix;
  }

  /** Whether the session's folder is its reader's. */
  get same(): boolean {
    return this.#prefix === "";
  }

  /** `path`, relative to the reader's folder, as the session names it; an absolute path is left as it is. */
  toSession(path: string): string {
    if (this.#prefix === "" || isAbsolute(path)) return path;
    return posix.relative(this.#prefix, path === "" || path === "." ? "" : path) || ".";
  }

  /** `path`, as the session names it, relative to the reader's folder; an absolute path is left as it is. */
  toReader(path: string): string {
    if (this.#prefix === "" || isAbsolute(path)) return path;
    const joined = posix.normalize(posix.join(this.#prefix, path));
    return joined === "." ? "" : joined;
  }
}

/**
 * `auditor`, asked with the reader's paths, which it is asked with as the session names them (`paths`). It has each
 * method `auditor` has, and no other: the bridge reads an absent method as an auditor that does not do that.
 */
export function folderAuditor(auditor: CodeRuleAuditor, paths: FolderPaths): CodeRuleAuditor {
  const toSession = (path: string): string => paths.toSession(path);
  const edits = (from: readonly CodeRuleEdit[]): CodeRuleEdit[] => from.map(edit => ({ ...edit, path: toSession(edit.path) }));
  const view = (asked: WalkView): WalkView => ({
    acceptsPath: path => asked.acceptsPath(toSession(path)),
    ...(asked.ignoresPath === undefined ? {} : { ignoresPath: (path: string, directory: boolean) => asked.ignoresPath!(toSession(path), directory) }),
    ...(asked.sourceRoot === undefined ? {} : { sourceRoot: (path: string) => asked.sourceRoot!(toSession(path)) }),
    ...(asked.folderListed === undefined ? {} : { folderListed: (path: string, holdsGitEntry: boolean) => asked.folderListed!(toSession(path), holdsGitEntry) }),
  });
  const optional = <K extends keyof CodeRuleAuditor>(key: K, method: NonNullable<CodeRuleAuditor[K]>): Partial<CodeRuleAuditor> =>
    auditor[key] === undefined ? {} : { [key]: method };
  return {
    openWorkspace: async sessionId => await auditor.openWorkspace(sessionId),
    acceptsPath: path => auditor.acceptsPath(toSession(path)),
    auditGeneratedEdits: async (sessionId, batch) => await auditor.auditGeneratedEdits(sessionId, { ...batch, edits: edits(batch.edits) }),
    close: async options => await auditor.close(options),
    ...optional("refreshCodeRules", () => auditor.refreshCodeRules!()),
    ...optional("refreshOwners", from => auditor.refreshOwners!(from?.map(toSession))),
    ...optional("prepareRules", async from => await auditor.prepareRules!(from.map(toSession))),
    ...optional("rulesBuiltAhead", async () => await auditor.rulesBuiltAhead!()),
    ...optional("updateSettings", settings => auditor.updateSettings!(settings)),
    ...optional("ignoresPath", (path, directory) => auditor.ignoresPath!(toSession(path), directory)),
    ...optional("walkView", root => view(auditor.walkView!(root))),
    ...optional("ignoredEdit", path => auditor.ignoredEdit!(toSession(path))),
    ...optional("sourceRoot", path => auditor.sourceRoot!(toSession(path))),
    ...optional("workingCheckout", path => auditor.workingCheckout!(toSession(path))),
    ...optional("ignoreRuleRoots", () => auditor.ignoreRuleRoots!()),
    ...optional("adoptEdits", async (sessionId, batch) => await auditor.adoptEdits!(sessionId, { ...batch, edits: edits(batch.edits) })),
    ...optional("settleGeneratedEdits", async only => await auditor.settleGeneratedEdits!(only)),
    ...optional("settleUnwaitedChecks", async budgetMs => await auditor.settleUnwaitedChecks!(budgetMs)),
    ...optional("steeringWaitsForLog", () => auditor.steeringWaitsForLog!()),
    ...optional("turnEnded", () => auditor.turnEnded!()),
    ...optional("audit", async (sessionId, input) => await auditor.audit!(sessionId, input.paths === undefined ? input : { ...input, paths: input.paths.map(toSession) })),
    ...optional("interrupt", options => auditor.interrupt!(options)),
    ...optional("settle", async () => await auditor.settle!()),
  };
}
