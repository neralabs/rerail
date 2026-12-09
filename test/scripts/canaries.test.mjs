// The consumer canaries (scripts/release/candidates/canaries.mjs): each consumer repository's own test workflow, run on
// the release candidate before promotion. `verdict` judges one run against the candidate set, and `canarySummary` is what
// the public run page shows, which names no consumer repository, links to no consumer run and names no check. `gh` is
// stubbed: these tests reach no network.
//
//   node --test test/scripts/canaries.test.mjs   (part of npm run test:scripts)

import assert from "node:assert/strict";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { after, describe, it } from "node:test";
import { canaryArtifactName, canarySummary, parseConsumers, readResult, verdict } from "../../scripts/release/candidates/canaries.mjs";

const scratch = mkdtempSync(join(tmpdir(), "canaries-"));
after(() => rmSync(scratch, { recursive: true, force: true }));

const SET = {
  core: "0.2.4",
  packs: { "@neralabs/rerail-pack-react": "0.1.13", "@neralabs/rerail-pack-python": "0.2.0" },
  leftOut: {},
};
const RUN = { conclusion: "success", url: "https://github.com/example-org/consumer-a/actions/runs/1" };
const read = (result) => ({ result });

describe("verdict", () => {
  it("gives no result, with the reason, when there is no run", () => {
    assert.deepEqual(verdict(SET, undefined, {}, "not found within 2 minutes"), { result: "no result", reason: "not found within 2 minutes" });
  });

  it("fails a run that did not succeed", () => {
    assert.deepEqual(verdict(SET, { ...RUN, conclusion: "failure" }, {}), { result: "failed", reason: "its run concluded failure" });
  });

  it("gives no result for a successful run whose result.json cannot be read", () => {
    assert.deepEqual(verdict(SET, RUN, { problem: "unreadable result.json: no core" }), { result: "no result", reason: "unreadable result.json: no core" });
  });

  it("fails a run of another core", () => {
    assert.deepEqual(verdict(SET, RUN, read({ core: "0.2.3", packs: {} })), { result: "failed", reason: "ran core 0.2.3, not the candidate 0.2.4" });
  });

  it("fails a run of a pack at a version the set does not hold", () => {
    assert.deepEqual(verdict(SET, RUN, read({ core: "0.2.4", packs: { "@neralabs/rerail-pack-react": "0.1.12" } })), {
      result: "failed",
      reason: "ran @neralabs/rerail-pack-react 0.1.12, not the candidate's 0.1.13",
    });
  });

  it("fails a run of a pack the set does not hold", () => {
    assert.deepEqual(verdict(SET, RUN, read({ core: "0.2.4", packs: { "@neralabs/rerail-pack-vue": "0.1.0" } })), {
      result: "failed",
      reason: "ran @neralabs/rerail-pack-vue, which the candidate set does not hold",
    });
  });

  it("passes a run of the candidate core and some of its packs", () => {
    assert.deepEqual(verdict(SET, RUN, read({ core: "0.2.4", packs: { "@neralabs/rerail-pack-react": "0.1.13" } })), { result: "passed", reason: "" });
  });
});

describe("readResult", () => {
  it("reads a consumer's result.json", () => {
    const path = join(scratch, "good.json");
    writeFileSync(path, JSON.stringify({ core: "0.2.4", packs: {}, checks: [] }));
    assert.deepEqual(readResult(path), { result: { core: "0.2.4", packs: {} } });
  });

  for (const [name, text] of [["not JSON", "not json"], ["no core", '{"packs":{}}'], ["packs not an object", '{"core":"0.2.4","packs":"x"}']]) {
    it(`gives a problem for a result.json with ${name}`, () => {
      const path = join(scratch, `${name}.json`);
      writeFileSync(path, text);
      const { result, problem } = readResult(path);
      assert.equal(result, undefined);
      assert.match(problem, /^unreadable result\.json/u);
    });
  }

  it("gives a problem for a missing result.json", () => {
    assert.match(readResult(join(scratch, "absent.json")).problem, /^unreadable result\.json/u);
  });
});

describe("parseConsumers", () => {
  it("reads the consumers the repository variable lists", () => {
    const consumers = [{ label: "Reviewer", repository: "o/r", workflow: "rerail-canary.yml", ref: "main" }];
    assert.deepEqual(parseConsumers(JSON.stringify(consumers)), consumers);
  });

  it("refuses an entry missing a field, naming it", () => {
    assert.throws(() => parseConsumers('[{"label":"X"}]'), /X/u);
  });

  it("refuses a repository that is not owner/name", () => {
    assert.throws(() => parseConsumers('[{"label":"X","repository":"r","workflow":"w.yml","ref":"main"}]'), /owner\/name/u);
  });

  it("refuses text that is not a JSON array", () => {
    assert.throws(() => parseConsumers("{}"), /array/u);
  });
});

describe("canarySummary", () => {
  const entries = [
    { label: "Reviewer", requestId: "9-1-0", verdict: { result: "passed", reason: "" } },
    { label: "Fleet", requestId: "9-1-1", verdict: { result: "no result", reason: "no canary workflow" } },
  ];
  const summary = canarySummary(entries, "abc123");

  it("gives each consumer's label, result, reason and request id, and the set's hash", () => {
    for (const text of ["Reviewer", "Fleet", "passed", "no result — no canary workflow", "9-1-0", "9-1-1", "abc123"]) assert.ok(summary.includes(text), text);
  });

  it("names no repository and links nowhere", () => {
    assert.ok(!summary.includes("o/r"));
    assert.ok(!summary.includes("https://"));
  });

  it("names the artifact for a set by its hash", () => {
    assert.equal(canaryArtifactName("abc123"), "journeys-canaries-abc123");
  });
});
