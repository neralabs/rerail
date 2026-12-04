/**
 * A clone whose id file (`.git/rerail-repository-id`) Rerail refuses: every reader takes the checkout recorded at its
 * path as the clone's own and names the file and why; no writer records anything new for it. A clone with no id file
 * at all reads as one never recorded, or one made again at a removed clone's path.
 */
import { execFileSync } from "node:child_process";
import { chmodSync, mkdirSync, readFileSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { mkdtemp } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it, type TestContext } from "vitest";
import { createRerailApi, DatabaseApiStores, operations } from "../../../../src/api/index.js";
import { startRerail } from "../../../../src/cli/index.js";
import { hookRerailStarted } from "../../../../src/harness/index.js";
import { idRefusedNotice, readCloneIdAt, repositoryIdentityLocation } from "../../../../src/engine/catalog/repository-identity.js";
import { createCheckoutResolver, listRepositories, lookupCheckout, recordCheckout } from "../../../../src/engine/catalog/repository-registry.js";
import { loadRuleCatalog } from "../../../../src/engine/catalog/rule-catalog.js";
import { CheckoutCatalogs } from "../../../../src/engine/code-rule/code-rule-dsl-catalog.js";
import { codeRuleSchema } from "../../../../src/engine/code-rule/code-rule-schema.js";
import { openRerailDatabase } from "../../../../src/engine/storage/database.js";
import { startStateReader, workspaceStartState } from "../../../../src/runtime/index.js";
import { fakeSetupEnvironment } from "../../../support/fake-setup-environment.js";
import { symlinkOrSkip } from "../../../support/platform/links.js";
import { removeFolder } from "../../../support/platform/remove-folder.js";
import { setUpTestRepository } from "../../../support/repository-rules.js";
import { startTestRepository } from "../../../support/started-repository.js";

/** A rule of the person's own, which a session's rule checks in the checkout run while its repository is set up. */
const printRule = codeRuleSchema.parse({
  clauses: [{
    id: "test:no-print:check",
    violation: { anchor: "witness.span", code: "FORBIDDEN_PRINT", message: "No print" },
    forbid: { ast: { language: "python", rule: { pattern: "print($ARG)" } } },
  }],
  format: "rerail.policy/v1",
  id: "test:no-print",
  mode: "block",
  revision: 1,
  scope: { exclude: [], include: ["**/*.py"] },
});

const cleanups: Array<() => Promise<void>> = [];
afterEach(async () => {
  for (const cleanup of cleanups.splice(0).reverse()) await cleanup();
});

/** A started clone with no remote, recorded in a database of its own: its folder, id file, database and key. */
async function startedClone() {
  const root = realpathSync(await mkdtemp(join(tmpdir(), "rerail-refused-id-")));
  cleanups.push(() => removeFolder(root));
  const clone = join(root, "app");
  mkdirSync(clone);
  const git = (...args: string[]) => execFileSync("git", ["-c", "user.name=t", "-c", "user.email=t@t", ...args], { cwd: clone, stdio: "ignore" });
  git("init", "-q", "-b", "main");
  git("commit", "-q", "--allow-empty", "-m", "first");
  const databasePath = join(root, "rerail.sqlite");
  const repositoryKey = startTestRepository(clone, databasePath);
  const identityPath = repositoryIdentityLocation(clone).identityPath;
  return { root, clone, databasePath, repositoryKey, identityPath, cloneId: readFileSync(identityPath, "utf8").trim() };
}

type Clone = Awaited<ReturnType<typeof startedClone>>;

/** Each state the file was put in, as a person's clone can come to have it, and the words Rerail refuses it with. */
const REFUSED: ReadonlyArray<readonly [string, (clone: Clone, context: TestContext) => void, RegExp]> = [
  ["empty", ({ identityPath }) => { writeFileSync(identityPath, ""); }, /^malformed Rerail repository identity at /u],
  ["given a second line", ({ identityPath, cloneId }) => { writeFileSync(identityPath, `${cloneId}\nsecond\n`); }, /^malformed Rerail repository identity at /u],
  ["cut to 20 characters", ({ identityPath, cloneId }) => { writeFileSync(identityPath, cloneId.slice(0, 20)); }, /^malformed Rerail repository identity at /u],
  ["not readable", ({ identityPath }, context) => { unreadable(identityPath, context); }, /^Rerail repository identity at .* cannot be read: permission denied$/u],
  ["a folder", ({ identityPath }) => { rmSync(identityPath); mkdirSync(identityPath); }, /^Rerail repository identity at .* is not a regular file$/u],
  ["a link", ({ identityPath, root }, context) => {
    writeFileSync(join(root, "elsewhere"), readFileSync(identityPath));
    rmSync(identityPath);
    symlinkOrSkip(context, join(root, "elsewhere"), identityPath);
  }, /^Rerail repository identity at .* is not a regular file$/u],
];

/** Takes read permission off `path`; skipped where modes do not refuse the owner (Windows, root). */
function unreadable(path: string, context: TestContext): void {
  if (process.platform === "win32" || process.getuid?.() === 0) context.skip();
  chmodSync(path, 0o000);
  cleanups.push(async () => { chmodSync(path, 0o600); });
}

/** Every read that only looks at `clone`: the lookups' checkout, the daemon's and the hooks' start checks. */
async function reads(clone: Clone) {
  const database = openRerailDatabase(clone.databasePath, { readonly: true });
  try {
    return {
      lookup: lookupCheckout(database, clone.clone),
      resolver: createCheckoutResolver(database)(clone.clone),
      daemon: startStateReader(database)(clone.clone),
      hook: await hookRerailStarted("claude-code", clone.clone, clone.databasePath),
      state: workspaceStartState(clone.clone, clone.databasePath),
    };
  } finally {
    database.$client.close();
  }
}

/** The repositories and checkouts recorded, as rows. */
function recorded(databasePath: string): unknown {
  const database = openRerailDatabase(databasePath, { readonly: true });
  try {
    const checkouts = database.$client.prepare("SELECT checkout_path, repository_key, clone_id FROM checkouts ORDER BY checkout_path").all();
    return { repositories: listRepositories(database).map(repository => repository.repositoryKey), checkouts };
  } finally {
    database.$client.close();
  }
}

describe("a clone id file Rerail refuses", () => {
  it.for(REFUSED)("is read as refused when %s, with its words, never as no file", async ([, damage, words], context) => {
    const clone = await startedClone();
    damage(clone, context);
    expect(readCloneIdAt(clone.identityPath)).toEqual({ kind: "refused", reason: expect.stringMatching(words) as unknown });
  });

  it("refuses an id Rerail made, cut short before its newline, as malformed, and takes every id of the earlier form a writer ended, one that starts as a made id too", async () => {
    const { root } = await startedClone();
    const at = (text: string): unknown => {
      writeFileSync(join(root, "id"), text);
      return readCloneIdAt(join(root, "id"));
    };
    const malformed = { kind: "refused", reason: `malformed Rerail repository identity at ${join(root, "id")}` };
    const startsAsMade = ["git:42", "git:cafe", "git:deadbeef", "deadbeef-0"];
    for (const cut of ["git:", "git:9d70", "git:9d703a2c-1234-56", "9d703a2c-1234-5678-9abc-def0123456", ...startsAsMade]) expect(at(cut), cut).toEqual(malformed);
    expect(at("git:9d703a2c-1234-5678-9abc-def012345678\n")).toEqual({ kind: "id", cloneId: "git:9d703a2c-1234-5678-9abc-def012345678" });
    for (const id of ["legacy-id", "git:myproject", "20240101-api", "deadbeef-main", ...startsAsMade]) expect(at(`${id}\n`), id).toEqual({ kind: "id", cloneId: id });
    for (const id of ["git:myproject", "deadbeef-main"]) expect(at(id), `${id} with no newline`).toEqual({ kind: "id", cloneId: id });
  });

  it.for(REFUSED)("leaves a clone with no remote whose id file is %s on the checkout recorded at its path, says why and the id it was recorded with, and heals once that id is put back", async ([, damage, words], context) => {
    const clone = await startedClone();
    damage(clone, context);
    const read = await reads(clone);
    expect(read.lookup).toMatchObject({
      repositoryKey: clone.repositoryKey, checkoutPath: clone.clone, idRefused: expect.stringMatching(words) as unknown, recordedCloneId: clone.cloneId,
    });
    expect(read.resolver).toEqual(read.lookup);
    expect({ daemon: read.daemon, hook: read.hook, state: read.state }).toEqual({ daemon: "not-set-up", hook: true, state: "not-set-up" });
    await removeFolder(clone.identityPath);
    writeFileSync(clone.identityPath, `${read.lookup?.recordedCloneId ?? ""}\n`);
    const checkout = { checkoutPath: clone.clone, repositoryKey: clone.repositoryKey, cloneId: clone.cloneId, git: true, main: true };
    expect(await reads(clone)).toEqual({ lookup: checkout, resolver: checkout, daemon: "not-set-up", hook: true, state: "not-set-up" });
  });

  it("reads a clone with no id file apart from one whose file is refused: as a removed clone's path, as before", async () => {
    const clone = await startedClone();
    writeFileSync(clone.identityPath, "");
    expect((await reads(clone)).lookup?.repositoryKey).toBe(clone.repositoryKey);
    rmSync(clone.identityPath);
    expect(await reads(clone)).toEqual({ lookup: undefined, resolver: undefined, daemon: "stopped", hook: false, state: "stopped" });
  });

  it.for(REFUSED)("records nothing for a clone whose id file is %s: no id over it, no second repository", async ([, damage, words], context) => {
    const clone = await startedClone();
    damage(clone, context);
    const before = recorded(clone.databasePath);
    const database = openRerailDatabase(clone.databasePath);
    try {
      expect(() => recordCheckout(database, clone.clone, "person")).toThrow(words);
    } finally {
      database.$client.close();
    }
    expect(recorded(clone.databasePath)).toEqual(before);
    expect(readCloneIdAt(clone.identityPath)).toMatchObject({ kind: "refused" });
  });

  it.for(REFUSED.slice(0, 3))("makes `rerail start` say why before any question where the id file is %s, recording nothing", async ([, damage, words], context) => {
    const clone = await startedClone();
    damage(clone, context);
    const before = recorded(clone.databasePath);
    const lines: string[] = [];
    const io = { lane: "agent" as const, say: (text: string) => { lines.push(text); } };
    await expect(startRerail(clone.clone, io, { databasePath: clone.databasePath, environment: fakeSetupEnvironment() })).rejects.toThrow(words);
    expect(lines).toEqual([]);
    expect(recorded(clone.databasePath)).toEqual(before);
  });

  it("goes on checking a session's edits by the checkout's rules while its id file is refused, and stops once the file is removed", async () => {
    const clone = await startedClone();
    setUpTestRepository(clone.clone, { library: [{ kind: "code", rule: printRule }] }, clone.databasePath);
    const catalogs = new CheckoutCatalogs(clone.databasePath, { ruleCatalog: loadRuleCatalog() });
    try {
      const catalog = catalogs.catalog(clone.clone);
      const ruleIds = (): string[] => catalog.snapshot().codeRules.map(({ id }) => id);
      expect(ruleIds()).toEqual(["test:no-print"]);
      writeFileSync(clone.identityPath, "");
      catalog.refresh();
      expect({ eligibility: catalogs.eligibility(clone.clone), rules: ruleIds() }).toEqual({ eligibility: "ok", rules: ["test:no-print"] });
      rmSync(clone.identityPath);
      catalog.refresh();
      expect({ eligibility: catalogs.eligibility(clone.clone), rules: ruleIds() }).toEqual({ eligibility: "unrecorded", rules: [] });
    } finally {
      catalogs.close();
    }
  });

  it("gives the dashboard the checkout recorded at the path, its rules, why its id file is refused and the id it was recorded with, and no reason while it reads", async () => {
    const clone = await startedClone();
    const stores = new DatabaseApiStores(clone.databasePath, {
      health: () => ({ pid: process.pid, database: { path: clone.databasePath, exists: true }, native: { ok: true } }),
      origin: () => "http://127.0.0.1:4737",
    });
    cleanups.push(async () => stores.close());
    const app = createRerailApi(stores, operations, { version: "0.0.0-test" });
    const read = async (): Promise<{ status: number; body: unknown }> => {
      const response = await app.request(`/api/repository?${new URLSearchParams({ checkout: clone.clone })}`);
      return { status: response.status, body: await response.json() };
    };
    const reading = await read();
    expect(reading.status).toBe(200);
    expect((reading.body as { checkout: object }).checkout).not.toHaveProperty("idRefused");
    writeFileSync(clone.identityPath, "");
    const page = await read();
    expect(page.status).toBe(200);
    expect(page.body).toMatchObject({
      repository: { repositoryKey: clone.repositoryKey },
      checkout: { checkoutPath: clone.clone, idRefused: idRefusedNotice(`malformed Rerail repository identity at ${clone.identityPath}`, clone.cloneId) },
    });
    expect((page.body as { checkout: { idRefused: string } }).checkout.idRefused).toContain(`This checkout was recorded with the id ${clone.cloneId}.`);
    expect((await app.request(`/api/repository/rules?${new URLSearchParams({ checkout: clone.clone })}`)).status).toBe(200);
  });
});
