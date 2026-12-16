import { mkdirSync, mkdtempSync, realpathSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { expect, it, vi } from "vitest";
import { rerailRuleDocuments } from "../../../src/engine/catalog/rerail-rules/rerail-rule.js";
import { readRuleCatalog } from "../../../src/engine/catalog/rule-catalog.js";
import { rrBudgets } from "../../../src/engine/rr/rr-budgets.js";
import { RrSession } from "../../../src/engine/rr/rr-session.js";
import { PACK_RULE_TIMEOUT } from "../../support/engine/pack-rerail-rule.js";
import { profileRequests } from "../../support/engine/rr-profile.js";
import { repositoryPath } from "../../support/oracles.js";
import { removeFolder } from "../../support/platform/remove-folder.js";
import { runProgram } from "../../support/processes/run-program.js";

function nodePolicies(): string[] {
  const { documents, packs, skipped } = readRuleCatalog([repositoryPath("packs", "node")]);
  expect(skipped).toEqual([]);
  return packs.get("node")!.rules.filter(rule => rule.on).flatMap(({ id }) => {
    const document = documents.get(id);
    const parts = document?.kind === "rerail" ? rerailRuleDocuments(document.rule) : [];
    return parts.every(part => part.fileLocal) ? [] : parts.map(part => part.path);
  });
}

function project(root: string, modules: string[]): void {
  mkdirSync(join(root, "src"), { recursive: true });
  writeFileSync(join(root, "package.json"), JSON.stringify({ name: "example", version: "1.0.0", type: "module", engines: { node: ">=22" } }));
  writeFileSync(join(root, "tsconfig.json"), JSON.stringify({ compilerOptions: { strict: true, target: "ES2022", module: "NodeNext" }, include: ["src"] }));
  modules.forEach((file, index) => writeFileSync(join(root, file), `export const value${index}: number = ${index};\n`));
  const git = (...args: string[]) => runProgram("git", args, { cwd: root });
  git("init", "-q", "-b", "main");
  git("add", "-A");
  git("-c", "user.name=Example", "-c", "user.email=example@example.org", "commit", "-q", "-m", "base");
}

it("lists the checkout once after a one-line edit across the Node pack's cross-file groups", async () => {
  const folder = realpathSync(mkdtempSync(join(tmpdir(), "rr-node-edit-")));
  let session: RrSession | undefined;
  try {
    const root = join(folder, "project");
    const modules = Array.from({ length: 2000 }, (_, index) => `src/mod_${index}.ts`);
    project(root, modules);
    const policies = nodePolicies();
    expect(policies.length).toBeGreaterThan(1);
    const reports = profileRequests(join(folder, "profile"));
    session = new RrSession({ ...rrBudgets(), threads: 1 });
    const first = await session.run(root, { policies }, PACK_RULE_TIMEOUT);
    expect(first).toMatchObject({ status: "completed", failures: [], findings: [] });
    reports();
    writeFileSync(join(root, "src/mod_0.ts"), "export const value0: number = 2;\n");
    const edited = await session.run(root, { policies }, PACK_RULE_TIMEOUT);
    expect(edited).toMatchObject({ status: "completed", failures: [], findings: [] });
    expect(edited.status === "completed" && edited.paths?.filter(path => path.endsWith(".ts")).sort()).toEqual(modules.sort());
    // The session lists the paths above before the first program report starts. No group should list them again.
    expect(reports().filter(line => /^  - \d+ files from Git \(\d+ overlays: changed, staged or untracked\), no walk/u.test(line))).toEqual([]);
  } finally {
    await session?.close();
    vi.unstubAllEnvs();
    await removeFolder(folder);
  }
}, PACK_RULE_TIMEOUT);
