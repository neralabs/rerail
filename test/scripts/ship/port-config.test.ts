// scripts/ship/port-config.ts: the `config` a pack's conformance.json ports set, which the shippability bar and the
// translation suite score a tool's recorded fixtures at, and the one config a run-policies run gives all its rules.

import { mkdtemp, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { portConfigs, sharedConfig } from "../../../scripts/ship/port-config.js";
import { repositoryPath } from "../../support/oracles.js";
import { removeFolder } from "../../support/platform/remove-folder.js";

const roots: string[] = [];
afterEach(async () => {
  await Promise.all(roots.splice(0).map(async root => await removeFolder(root)));
});

/** A conformance.json of `rules` in a fresh folder; its path. */
async function conformance(rules: unknown[]): Promise<string> {
  const root = await mkdtemp(join(tmpdir(), "rerail-port-config-"));
  roots.push(root);
  const path = join(root, "conformance.json");
  await writeFile(path, JSON.stringify({ pack: "p", rules }));
  return path;
}

describe("the ports' config", () => {
  it("is the complexity pack's ceiling of 6 for every port, by rule id", () => {
    const configs = portConfigs(repositoryPath("packs", "complexity", "conformance.json"));
    expect(configs.size).toBe(8);
    expect([...configs.values()].every(config => JSON.stringify(config) === '{"ceiling":6}')).toBe(true);
    expect(configs.get("complexity-cyclomatic-php")).toEqual({ ceiling: 6 });
  });

  it("leaves out a port without config, and a pack without a conformance.json", async () => {
    const path = await conformance([{ id: "a", policy: "rules/a.json" }, { id: "b", policy: "rules/b.json", config: { max: 2 } }]);
    expect([...portConfigs(path)]).toEqual([["b", { max: 2 }]]);
    expect(portConfigs(join(tmpdir(), "no-such-pack", "conformance.json")).size).toBe(0);
  });

  it("refuses two ports of one rule at different config, and takes two at the same", async () => {
    const same = await conformance([{ id: "a1", policy: "rules/a.json", config: { max: 2 } }, { id: "a2", policy: "rules/a.json", config: { max: 2 } }]);
    expect(portConfigs(same).get("a")).toEqual({ max: 2 });
    const different = await conformance([{ id: "a1", policy: "rules/a.json", config: { max: 2 } }, { id: "a2", policy: "rules/a.json", config: { max: 3 } }]);
    expect(() => portConfigs(different)).toThrow(/ports of a set different config/u);
  });
});

describe("the one config of a run", () => {
  const configs = new Map([["a", { max: 2 }], ["b", { max: 2 }], ["c", { max: 3 }]]);

  it("is the config the rules share, or none when none is configured", () => {
    expect(sharedConfig(configs, ["a", "b"])).toEqual({ max: 2 });
    expect(sharedConfig(configs, ["d", "e"])).toBeUndefined();
    expect(sharedConfig(configs, [])).toBeUndefined();
  });

  it("refuses rules at different config, a rule at its defaults among them", () => {
    expect(() => sharedConfig(configs, ["a", "c"])).toThrow(/different config/u);
    expect(() => sharedConfig(configs, ["a", "d"])).toThrow(/different config/u);
  });
});
