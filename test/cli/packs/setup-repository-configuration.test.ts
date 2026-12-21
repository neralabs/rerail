/** Set-up in a repository that keeps its own Rerail configuration in `.rerail`. */
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";

// The pack matcher's scan, passed through and watched: using the repository's configuration reads no code.
const readsRepository = vi.hoisted(() => vi.fn<(root: string) => void>());
vi.mock("../../../src/engine/catalog/rule-pack-matcher.js", async (importOriginal) => {
  const actual = await importOriginal<{ scanRepository: (root: string) => unknown }>();
  return { ...actual, scanRepository: (root: string) => (readsRepository(root), actual.scanRepository(root)) };
});
import { openRerailDatabase, ruleAttachments } from "../../../src/engine/index.js";
import { repositoryConfiguration } from "../../../src/setup/index.js";
import { runSetup, runSetupStep } from "../../../src/cli/repository-setup.js";
import { setupStepSchema } from "../../../src/harness/index.js";
import { workspaceStartState } from "../../../src/runtime/index.js";
import { directoryPackStore } from "../../support/directory-pack-store.js";
import { fakeSetupEnvironment } from "../../support/fake-setup-environment.js";
import { removeInstalledPacks } from "../../support/installed-packs.js";
import { agentIo, fixture, removeFixtures, request, SETUP_TIMEOUT_MS, terminalIo, TYPESCRIPT, type Fixture } from "../../support/repository-setup.js";

afterEach(async () => {
  readsRepository.mockClear();
  removeInstalledPacks();
  vi.unstubAllEnvs();
  await removeFixtures();
});

/** A rule that flags `code` in TypeScript files. */
const needle = (id: string, code: string): unknown => ({
  format: "rerail.policy/v1", id, revision: 1, mode: "steer", description: `Keep ${code} out.`,
  scope: { include: ["**/*.ts"], exclude: [] },
  clauses: [{ id: "needle", violation: { code, anchor: "witness.span", message: `No ${code}` }, forbid: { regex: { pattern: code, source: "file.content" } } }],
});

function writeRule(directory: string, id: string, code: string): void {
  mkdirSync(directory, { recursive: true });
  writeFileSync(join(directory, `${id}.json`), JSON.stringify(needle(id, code)));
}

function writePacksFile(root: string, text: unknown): void {
  mkdirSync(join(root, ".rerail"), { recursive: true });
  writeFileSync(join(root, ".rerail", "packs.json"), typeof text === "string" ? text : JSON.stringify({ schema: "rerail.packs/1", packs: text }));
}

/** Where each pack is attached in the repository: `<pack>@<folder>`. */
function attachments(setup: Fixture): string[] {
  const database = openRerailDatabase(setup.databasePath, { readonly: true });
  try {
    return database.select().from(ruleAttachments).all().map(row => `${row.sourceId}@${row.folder}`).sort();
  } finally {
    database.$client.close();
  }
}

const TS_VERSION = TYPESCRIPT[0]!.version;

describe("set-up where the repository keeps its own Rerail configuration in .rerail", { timeout: SETUP_TIMEOUT_MS }, () => {
  it("offers the repository's own rules before it asks to scan, and starts with them alone, reading no code", async () => {
    const setup = await fixture();
    writeRule(join(setup.repo, ".rerail", "rules"), "own-rule", "OWN");
    const environment = fakeSetupEnvironment();

    const asked = agentIo();
    expect((await runSetup(asked, request(setup, environment))).status).toBe("waiting");
    expect(asked.text()).toContain("acme-api has its own Rerail configuration. Use it?");
    expect(asked.text()).toMatch(/^ {4}\.rerail\/rules {2}1 rule of the repo’s own$/mu);
    expect(asked.text()).toContain("--answer use-config");
    expect(asked.text()).toContain("--answer scan");
    expect(asked.text()).not.toContain("Find rule packs for");

    await runSetup(agentIo(), request(setup, environment, { answer: "use-config", repo: setup.repo }));
    expect(workspaceStartState(setup.repo, setup.databasePath)).toBe("started");
    expect(attachments(setup)).toEqual([]);
    expect(readsRepository).not.toHaveBeenCalled();
  });

  it("asks it in rerail setup --json as a step OMP and Pi parse, with each answer's arguments", async () => {
    const setup = await fixture();
    writeRule(join(setup.repo, ".rerail", "rules"), "own-rule", "OWN");
    const step = setupStepSchema.parse(JSON.parse(JSON.stringify(await runSetupStep(request(setup, fakeSetupEnvironment())))));
    expect(step.step).toBe("repo-config");
    expect(step.question?.id).toBe("repo-config");
    expect(step.question?.options.map(option => option.answer)).toEqual(["use-config", "scan"]);
  });

  it("asks it again, with the error, for an answer's coding agents it does not know, and connects none", async () => {
    const setup = await fixture();
    writeRule(join(setup.repo, ".rerail", "rules"), "own-rule", "OWN");
    const environment = fakeSetupEnvironment();
    const asked = agentIo();
    expect(await runSetup(asked, request(setup, environment, { answer: "use-config", repo: setup.repo, agentsError: "Unknown coding agent: nope." })))
      .toEqual({ status: "waiting" });
    expect(asked.text()).toContain("Unknown coding agent: nope.");
    expect(asked.text()).toContain("acme-api has its own Rerail configuration. Use it?");
    expect(environment.connections).toEqual([]);
    expect(workspaceStartState(setup.repo, setup.databasePath)).not.toBe("started");
  });

  it("goes on to ask before scanning when the person chooses to scan instead", async () => {
    const setup = await fixture();
    writeRule(join(setup.repo, ".rerail", "rules"), "own-rule", "OWN");
    const terminal = terminalIo(["2"]);
    await runSetup(terminal, request(setup, fakeSetupEnvironment()));
    expect(terminal.text()).toContain("acme-api has its own Rerail configuration. Use it?");
    expect(terminal.text()).toContain("Find rule packs for acme-api?");
    expect(readsRepository).not.toHaveBeenCalled();

    const answered = agentIo();
    await runSetup(answered, request(setup, fakeSetupEnvironment(), { answer: "scan", repo: setup.repo }));
    expect(answered.text()).toContain("Find rule packs for acme-api?");
    expect(answered.text()).not.toContain("has its own Rerail configuration");
  });

  it("is not asked in a repository without .rerail, nor for a .rerail further down that no top-level file lists", async () => {
    const setup = await fixture();
    writeRule(join(setup.repo, "web", ".rerail", "rules"), "nested-rule", "NESTED");
    const asked = agentIo();
    await runSetup(asked, request(setup, fakeSetupEnvironment()));
    expect(asked.text()).not.toContain("has its own Rerail configuration");
    expect(asked.text()).toContain("Find rule packs for acme-api?");
  });

  it("lists the packs .rerail/packs.json names, installs the published ones at their versions and folders, and suggests no others", async () => {
    const setup = await fixture();
    mkdirSync(join(setup.repo, "src"));
    writeRule(join(setup.repo, "design", ".rerail", "rules"), "design-rule", "DESIGN");
    writePacksFile(setup.repo, [{ id: "typescript", version: TS_VERSION, folders: ["src"] }, { path: "design/.rerail", folders: ["design"] }]);
    const environment = fakeSetupEnvironment();

    const asked = agentIo();
    await runSetup(asked, request(setup, environment));
    expect(asked.text()).toContain(`typescript@${TS_VERSION}  from npm · in src`);
    expect(asked.text()).toContain("design/.rerail    pack design-rerail · 1 rule · in design");

    const started = agentIo();
    await runSetup(started, request(setup, environment, { answer: "use-config", repo: setup.repo }));
    expect(workspaceStartState(setup.repo, setup.databasePath)).toBe("started");
    // TypeScript and the folder pack: the summary counts the pack that runs without an attachment row.
    expect(started.text()).toContain("Rerail is on in acme-api · 2 rule packs");
    // The folder pack runs from the checkout without a row (`checkout-packs.ts`); the published one is added where listed.
    expect(attachments(setup)).toEqual(["typescript@src"]);
    expect(readsRepository).not.toHaveBeenCalled();
  });

  it("asks the catalog whether a pack kept in the repository runs: offers a >=0.2.1 pack, lists a rule it leaves out, and never offers one it refuses", async () => {
    const setup = await fixture();
    const rule = (id: string, header = ""): string => [`.policy "${id}" revision 1`, ...(header === "" ? [] : [header]), `.description "No ternaries."`, ".language typescript", ".mode steer", `.scope include "**/*"`, `.violation T(at: node) "Ternary."`, `T(t) :- kind(t, "ternary_expression").`, ""].join("\n");
    const keptPack = (folder: string, id: string, range: string, rules: Record<string, string>): void => {
      const directory = join(setup.repo, folder, ".rerail");
      mkdirSync(join(directory, "rules"), { recursive: true });
      writeFileSync(join(directory, "pack.json"), JSON.stringify({
        format: "rerail.rule-pack/v1", id, name: id, category: "repository", covers: "The team's rules.", reason: "kept in the repository",
        match: { any: [{ files: ["**/*.ts"], label: "*.ts files" }] },
        rules: Object.keys(rules).map(rule => ({ id: rule, document: `rules/${rule}.rerail`, title: rule, group: id })),
      }));
      writeFileSync(join(directory, "package.json"), JSON.stringify({ name: `@acme/rerail-pack-${id}`, version: "1.0.0", files: ["pack.json", "rules"], peerDependencies: { "@neralabs/rerail": range } }));
      for (const [ruleId, text] of Object.entries(rules)) writeFileSync(join(directory, "rules", `${ruleId}.rerail`), text);
    };
    keptPack("web", "web-rules", ">=0.2.1", { "web-one": rule("web-one"), "web-later": rule("web-later", `.engine "99.0.0"`) });
    keptPack("kit", "kit-rules", ">=0.2.1", { "kit-one": rule("kit-one") });
    writePacksFile(setup.repo, [{ path: "web/.rerail" }, { path: "kit/.rerail", folders: ["kit"] }]);

    const ready = agentIo();
    await runSetup(ready, request(setup, fakeSetupEnvironment()));
    expect(ready.text()).toContain("web/.rerail  pack web-rules · 1 rule · 1 left out");
    expect(ready.text()).toContain("kit/.rerail  pack kit-rules · 1 rule · in kit");
    expect(ready.text()).toContain("This Rerail leaves these rules out, and runs the rest:");
    expect(ready.text()).toMatch(/web\/\.rerail\/rules\/web-later\.rerail: .*requires Rerail engine 99\.0\.0.*`rerail update` installs the newest Rerail/u);
    expect(ready.text()).toContain("--answer use-config");

    keptPack("kit", "kit-rules", ">=99.0.0", { "kit-one": rule("kit-one") });
    const refused = agentIo();
    await runSetup(refused, request(setup, fakeSetupEnvironment()));
    expect(refused.text()).toContain("It can’t be used as it is:");
    expect(refused.text()).toContain(".rerail/packs.json lists kit/.rerail, which does not run: it needs a newer Rerail (>=99.0.0)");
    expect(refused.text()).not.toContain("--answer use-config");
  });

  it("offers only to scan, saying why, when .rerail/packs.json cannot be read", async () => {
    const setup = await fixture();
    writePacksFile(setup.repo, "{ \"schema\": ");
    const asked = agentIo();
    await runSetup(asked, request(setup, fakeSetupEnvironment()));
    expect(asked.text()).toContain("It can’t be used as it is:");
    expect(asked.text()).toContain(".rerail/packs.json is not valid JSON");
    expect(asked.text()).not.toContain("--answer use-config");
    expect(asked.text()).toContain("--answer scan");
  });

  it("checks .rerail/rerail.json against the configured home's core version, blocks use-config when outside range, and lists repository packs after use-config", async () => {
    const setup = await fixture();
    writeRule(join(setup.repo, ".rerail", "rules"), "own-rule", "OWN");
    writeRule(join(setup.repo, "design", ".rerail", "rules"), "design-rule", "DESIGN");
    writePacksFile(setup.repo, [{ path: "design/.rerail", folders: ["design"] }]);
    writeFileSync(join(setup.repo, ".rerail", "rerail.json"), JSON.stringify({ core: ">=0.5.0" }));

    // Direct unit check with explicit coreVersion.
    expect(repositoryConfiguration(setup.repo, { coreVersion: "0.2.7" })).toEqual({
      ownRules: 1,
      packs: [],
      channel: "latest",
      problem: "This repository needs Rerail >=0.5.0 (you have 0.2.7). Run rerail update.",
    });
    expect(repositoryConfiguration(setup.repo, { coreVersion: "0.5.0" })).toMatchObject({
      ownRules: 1,
      packs: [{ kind: "repository", id: "design-rerail", ruleCount: 1 }],
    });
    // A RERAIL_CHANNEL that is no channel is the configuration's problem, for a file that names none.
    vi.stubEnv("RERAIL_CHANNEL", "nope");
    expect(repositoryConfiguration(setup.repo, { coreVersion: "0.5.0" })).toMatchObject({ channel: "latest", problem: "RERAIL_CHANNEL takes latest, next, canary, not nope" });
    vi.stubEnv("RERAIL_CHANNEL", undefined);

    // Set-up resolves the core version of the Rerail home it is configuring (`environment.packs.home`),
    // even when it differs from the default `RERAIL_HOME`.
    const defaultHome = join(setup.root, "default-home");
    mkdirSync(join(defaultHome, "current"), { recursive: true });
    writeFileSync(join(defaultHome, "current", "package.json"), JSON.stringify({ name: "@neralabs/rerail", version: "0.2.7" }));
    vi.stubEnv("RERAIL_HOME", defaultHome);

    const configuredHome = join(setup.root, "configured-home");
    mkdirSync(join(configuredHome, "current"), { recursive: true });
    writeFileSync(join(configuredHome, "current", "package.json"), JSON.stringify({ name: "@neralabs/rerail", version: "0.2.7" }));
    const environment = fakeSetupEnvironment({ packs: directoryPackStore(undefined, ["typescript"], configuredHome) });

    const asked = agentIo();
    await runSetup(asked, request(setup, environment));
    expect(asked.text()).toContain("It can’t be used as it is:");
    expect(asked.text()).toContain("This repository needs Rerail >=0.5.0 (you have 0.2.7). Run rerail update.");
    expect(asked.text()).not.toContain("--answer use-config");
    expect(asked.text()).toContain("--answer scan");

    // When the configured home's active version satisfies the manifest (while default RERAIL_HOME stays 0.2.7),
    // set-up offers use-config and lists the repository pack in the summary after completing it.
    writeFileSync(join(configuredHome, "current", "package.json"), JSON.stringify({ name: "@neralabs/rerail", version: "0.6.0" }));
    const satisfied = agentIo();
    await runSetup(satisfied, request(setup, environment));
    expect(satisfied.text()).not.toContain("It can’t be used as it is:");
    expect(satisfied.text()).toContain("design/.rerail  pack design-rerail · 1 rule · in design");
    expect(satisfied.text()).toContain("--answer use-config");

    const started = agentIo();
    await runSetup(started, request(setup, environment, { answer: "use-config", repo: setup.repo }));
    expect(workspaceStartState(setup.repo, setup.databasePath)).toBe("started");
    expect(started.text()).toContain("Rerail is on in acme-api · 1 rule pack");
  });
});
