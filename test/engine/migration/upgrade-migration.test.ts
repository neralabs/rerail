import { existsSync, mkdtempSync, readdirSync, readFileSync, realpathSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
  applyMigration,
  planMigration,
  plannedRemove,
  plannedWrite,
  readTextIfFile,
  type MigrationOptions,
  type MigrationWrite,
  type StepPlan,
  type UpgradeContext,
  type UpgradeStep,
  type UpgradeStepId,
} from "../../../src/engine/migration/upgrade-migration.js";
import { removeFolderSync } from "../../support/platform/remove-folder.js";

const roots: string[] = [];
afterEach(() => {
  for (const root of roots.splice(0)) removeFolderSync(root);
});

function folder(prefix: string): string {
  const root = realpathSync(mkdtempSync(join(tmpdir(), prefix)));
  roots.push(root);
  return root;
}

const NOTHING: StepPlan = { pending: false, lines: [], files: [], database: false, items: [], questions: [] };

/**
 * A step that moves `old.json`'s `rules` into `new.json` and removes `old.json`, as the configuration step moves packs:
 * two writes, the new file first, planned from the disk each time.
 */
function movingStep(id: UpgradeStepId, scope: UpgradeStep["scope"], questions: StepPlan["questions"] = []): UpgradeStep {
  const writes = (root: string): { path: string; text: string | null }[] => {
    const old = readTextIfFile(join(root, "old.json"));
    if (old === undefined) return [];
    return [{ path: join(root, "new.json"), text: old }, { path: join(root, "old.json"), text: null }];
  };
  return {
    id,
    title: `moves old.json (${id})`,
    scope,
    async plan(context) {
      const files = writes(context.repository!).flatMap(write => {
        const planned = write.text === null ? plannedRemove(write.path, "old.json") : plannedWrite(write.path, write.text, "new.json");
        return planned === undefined ? [] : [planned];
      });
      const ids = (JSON.parse(readTextIfFile(join(context.repository!, "old.json")) ?? readTextIfFile(join(context.repository!, "new.json")) ?? "{\"rules\":[]}") as { rules: string[] }).rules;
      return { ...NOTHING, pending: files.length > 0, files, questions: files.length > 0 ? questions : [], items: ids.map(rule => ({ kind: "rule", id: rule, outcome: files.length > 0 ? "move" : "keep", from: "old.json", to: "new.json" })) };
    },
    async apply(context: UpgradeContext) {
      for (const write of writes(context.repository!)) {
        if (write.text === null) context.writer.remove(write.path);
        else context.writer.write(write.path, write.text);
      }
      return { lines: ["moved"], items: [] };
    },
  };
}

function setUp(steps: readonly UpgradeStep[], extra: Partial<MigrationOptions> = {}): { root: string; home: string; options: MigrationOptions } {
  const root = folder("rerail-migrate-repo-");
  const home = folder("rerail-migrate-home-");
  writeFileSync(join(root, "old.json"), `${JSON.stringify({ rules: ["a", "b"] })}\n`);
  return { root, home, options: { home, repository: root, coreVersion: "0.3.4", env: {}, steps, repositoryFiles: true, ...extra } };
}

/** Every file of `root`, with its text. */
const tree = (root: string): Record<string, string> => Object.fromEntries(readdirSync(root).sort().map(name => [name, readFileSync(join(root, name), "utf8")]));

describe("applyMigration", () => {
  it("plans without writing, applies the plan, and finds nothing to do when run again", async () => {
    const { root, options } = setUp([movingStep("configuration", "repository")]);
    const before = tree(root);
    const plan = await planMigration(options);
    expect(tree(root)).toEqual(before);
    expect(plan).toMatchObject({ applied: false, pending: true, steps: [{ step: "configuration", pending: true, waiting: null }] });
    expect(plan.steps[0]!.files.map(file => file.action)).toEqual(["write", "remove"]);
    expect(plan.steps[0]!.files[0]!.diff).toContain('+{"rules":["a","b"]}');

    const applied = await applyMigration(options);
    expect(applied).toMatchObject({ applied: true, pending: false, refused: [], steps: [{ applied: true, converged: true, result: ["moved"] }] });
    expect(tree(root)).toEqual({ "new.json": before["old.json"] });

    const writes: MigrationWrite[] = [];
    const again = await applyMigration(options, { beforeWrite: write => writes.push(write) });
    expect(writes).toEqual([]);
    expect(again).toMatchObject({ pending: false, backup: null, steps: [{ applied: false, pending: false }] });
    expect(again.steps[0]!.items.map(item => [item.id, item.outcome])).toEqual([["a", "keep"], ["b", "keep"]]);
  });

  it.each([0, 1])("a run stopped before write %i, run again, leaves what one run leaves", async index => {
    const whole = setUp([movingStep("configuration", "repository")]);
    await applyMigration(whole.options);

    const cut = setUp([movingStep("configuration", "repository")]);
    const stopped = await applyMigration(cut.options, {
      beforeWrite: (_write, at) => {
        if (at === index) throw new Error("stopped");
      },
    });
    expect(stopped.steps[0]).toMatchObject({ applied: false, stopped: "stopped" });
    const resumed = await applyMigration(cut.options);
    expect(resumed.steps[0]).toMatchObject({ applied: true, converged: true });
    expect(tree(cut.root)).toEqual(tree(whole.root));
  });

  it("removes the replacement of a file a run stopped while writing it left, and keeps one another running process writes", async () => {
    const { root, options } = setUp([movingStep("configuration", "repository")]);
    const stale = "new.json.99999999.0f8fad5b-d9cb-469f-a165-70867728950e.tmp";
    const running = `new.json.${process.ppid}.7c9e6679-7425-40de-944b-e07fc1f90ae7.tmp`;
    writeFileSync(join(root, stale), "{\"rules\":[");
    writeFileSync(join(root, running), "{\"rules\":[");
    await applyMigration(options);
    expect(readdirSync(root).sort()).toEqual(["new.json", running]);
  });

  it("leaves a step of the repository's for --repository-files, and applies one of this machine's", async () => {
    const { root, options } = setUp([movingStep("configuration", "repository")], { repositoryFiles: false });
    const document = await applyMigration(options);
    expect(document).toMatchObject({ pending: false, repositoryPending: true, steps: [{ applied: false, pending: true }] });
    expect(document.steps[0]!.waiting).toContain("--repository-files once every teammate, CI job and scanner of this repository runs Rerail 0.3.4 or later");
    expect(existsSync(join(root, "old.json"))).toBe(true);

    const machine = setUp([movingStep("personal-rules", "machine")], { repositoryFiles: false });
    expect(await applyMigration(machine.options)).toMatchObject({ pending: false, repositoryPending: false, steps: [{ applied: true, converged: true }] });
  });

  it("waits for an answer it was not given, and applies with it", async () => {
    const question = { id: "team:a", prompt: "Move a for the team?", choices: ["team", "personal"] };
    const { root, options } = setUp([movingStep("custom-rules", "repository", [question])]);
    const waiting = await applyMigration(options);
    expect(waiting).toMatchObject({ pending: true, refused: [], steps: [{ applied: false, stopped: null, waiting: "It needs an answer: --choose team:a=<team|personal>" }] });
    expect(existsSync(join(root, "old.json"))).toBe(true);
    expect(await applyMigration({ ...options, answers: new Map([["team:a", "team"]]) })).toMatchObject({ pending: false, steps: [{ applied: true, converged: true }] });
  });

  it("reports a step whose plan is still pending after it applied", async () => {
    const step = movingStep("configuration", "repository");
    const { options } = setUp([{ ...step, apply: async () => ({ lines: [], items: [] }) }]);
    expect(await applyMigration(options)).toMatchObject({ pending: true, steps: [{ applied: true, converged: false }] });
  });

  it.each(["refused", "failed", "not-converged", "unanswered"] as const)("does not repair configuration after an earlier %s repository step and enable it only on rerun", async blocked => {
    const earlier: UpgradeStep = {
      id: "custom-rules", title: "Custom rules", scope: "repository",
      async plan(context) {
        if (existsSync(join(context.repository!, "old.json"))) {
          return {
            ...NOTHING, pending: blocked !== "refused",
            items: blocked === "refused" ? [{ kind: "rule", id: "a", outcome: "refuse", reason: "the current configuration does not admit it" }] : [],
            questions: blocked === "unanswered" ? [{ id: "owner:a", prompt: "Share a?", choices: ["team"] }] : [],
          };
        }
        const file = plannedWrite(join(context.repository!, "shared.json"), "{\"id\":\"a\"}\n", "shared.json");
        return file === undefined ? NOTHING : { ...NOTHING, pending: true, files: [file] };
      },
      async apply(context) {
        if (existsSync(join(context.repository!, "old.json"))) {
          if (blocked === "failed") throw new Error("the current configuration refuses the move");
        } else context.writer.write(join(context.repository!, "shared.json"), "{\"id\":\"a\"}\n");
        return { lines: [], items: [] };
      },
    };
    const { root, options } = setUp([earlier, movingStep("configuration", "repository")]);
    const before = tree(root);
    for (let attempt = 0; attempt < 2; attempt += 1) {
      const result = await applyMigration(options);
      expect(result.steps[1]).toMatchObject({ applied: false, pending: true, waiting: expect.stringContaining("Configuration waits for unresolved repository migrations: custom-rules") });
      expect(tree(root)).toEqual(before);
      expect(result.backup).toBeNull();
    }
    // Explicitly choose the configuration-only repair before asking the complete pipeline to run again.
    expect((await applyMigration({ ...options, only: ["configuration"] })).steps[0]).toMatchObject({ applied: true, converged: true });
    expect(await applyMigration(options)).toMatchObject({ pending: false });
    expect(tree(root)).toEqual({ "new.json": before["old.json"], "shared.json": "{\"id\":\"a\"}\n" });
    const after = tree(root);
    expect(await applyMigration(options)).toMatchObject({ pending: false, backup: null });
    expect(tree(root)).toEqual(after);
  });

  it("copies each file a step changes, as it was, before it changes it", async () => {
    const { root, options } = setUp([movingStep("configuration", "repository")]);
    const old = readFileSync(join(root, "old.json"), "utf8");
    const { backup } = await applyMigration(options);
    const listed = JSON.parse(readFileSync(join(backup!, "backup.json"), "utf8")) as { files: { original: string; copy: string }[]; database: string | null };
    expect(listed.database).toBeNull();
    expect(listed.files.map(file => file.original)).toEqual([join(root, "old.json")]);
    expect(readFileSync(join(backup!, listed.files[0]!.copy), "utf8")).toBe(old);
  });

  it("refuses a second migration of the same home while one runs", async () => {
    const entered = Promise.withResolvers<void>();
    const held = Promise.withResolvers<void>();
    const step = movingStep("configuration", "repository");
    const { options } = setUp([{
      ...step,
      apply: async (context, plan) => {
        entered.resolve();
        await held.promise;
        return await step.apply(context, plan);
      },
    }]);
    const first = applyMigration(options);
    await entered.promise;
    await expect(applyMigration(options)).rejects.toThrow(/Another rerail migrate \(pid \d+\) is running on/u);
    held.resolve();
    expect(await first).toMatchObject({ steps: [{ converged: true }] });
  });
});
