// The consumer canaries (scripts/release/candidates/canaries.mjs): each consumer repository's own test workflow, run on
// the release candidate before promotion. `verdict` judges one run against the candidate set, and `canarySummary` is what
// the public run page shows, which names no consumer repository, links to no consumer run and names no check. `gh` is
// stubbed: these tests reach no network.
//
//   node --test test/scripts/canaries.test.mjs   (part of npm run test:scripts)

import assert from "node:assert/strict";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { after, describe, it } from "node:test";
import { candidateSetHash } from "../../scripts/release/candidates/candidate-set.mjs";
import { canaryArtifactName, canarySummary, createGh, main, parseConsumers, readResult, redact, requestIdOf, runCanaries, verdict } from "../../scripts/release/candidates/canaries.mjs";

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

const CONSUMER_A = { label: "Reviewer", repository: "example-org/consumer-a", workflow: "rerail-canary.yml", ref: "main" };
const CONSUMER_B = { label: "Fleet", repository: "example-org/consumer-b", workflow: "rerail-canary.yml", ref: "main" };

/** A clock that only moves when the code under test sleeps. */
function fakeClock() {
  let now = 0;
  return { now: () => now, sleep: async (ms) => void (now += ms) };
}

/**
 * `gh` as each consumer's repository answers it: `start` (the `workflow run` result), `listed: false` (`run list` never
 * shows the started run), `status` (what `run view` answers), and `result` (the result.json `run download` writes).
 */
function fakeExec(byRepository) {
  const calls = [];
  const ok = (stdout) => ({ code: 0, stdout, stderr: "" });
  const requestIdStarted = (repository) =>
    calls.find((call) => call[0] === "workflow" && call.includes(repository))?.find((arg) => arg.startsWith("request_id="))?.slice("request_id=".length);
  const exec = async (args) => {
    calls.push(args);
    const repository = args[args.indexOf("-R") + 1];
    const consumer = byRepository[repository];
    if (args[0] === "workflow") return consumer.start ?? ok("");
    if (args[1] === "list") {
      const listed = consumer.listed === false ? [] : [{ databaseId: 7, displayTitle: `rerail canary ${requestIdStarted(repository)}`, url: `https://github.com/${repository}/actions/runs/7` }];
      return ok(JSON.stringify(listed));
    }
    if (args[1] === "view") return ok(JSON.stringify(consumer.status ?? { status: "completed", conclusion: "success", url: `https://github.com/${repository}/actions/runs/7` }));
    if (args[1] === "download") {
      if (consumer.result === undefined) return { code: 1, stdout: "", stderr: "no artifact matches any of the names or patterns provided" };
      const dir = args[args.indexOf("-D") + 1];
      mkdirSync(dir, { recursive: true });
      writeFileSync(join(dir, "result.json"), JSON.stringify(consumer.result));
      return ok("");
    }
    throw new Error(`unexpected gh ${args.join(" ")}`);
  };
  return { exec, calls };
}

const PASSING = { result: { core: "0.2.4", packs: { "@neralabs/rerail-pack-react": "0.1.13" }, checks: [] } };

async function canaries(byRepository, consumers = [CONSUMER_A]) {
  const { exec, calls } = fakeExec(byRepository);
  const entries = await runCanaries({
    set: SET,
    hash: "abc123",
    consumers,
    gh: createGh(exec),
    clock: fakeClock(),
    requestId: (index) => `9-1-${index}`,
    runUrl: "https://example.test/run",
    scratch: mkdtempSync(join(scratch, "run-")),
  });
  return { entries, calls };
}

describe("runCanaries", () => {
  it("passes a consumer whose run on the candidate succeeded, by its label and request id", async () => {
    const { entries } = await canaries({ "example-org/consumer-a": PASSING });
    assert.deepEqual(entries, [{ label: "Reviewer", requestId: "9-1-0", verdict: { result: "passed", reason: "" } }]);
  });

  it("starts the consumer's workflow on the candidate set", async () => {
    const { calls } = await canaries({ "example-org/consumer-a": PASSING });
    const start = calls.find((call) => call[0] === "workflow");
    for (const arg of ["rerail-canary.yml", "main", "core=0.2.4", `packs=${JSON.stringify(SET.packs)}`, "request_id=9-1-0", "rerail_run=https://example.test/run"]) {
      assert.ok(start.includes(arg), arg);
    }
  });

  it("gives no result for a consumer with no canary workflow, and still runs the others", async () => {
    const { entries } = await canaries(
      {
        "example-org/consumer-a": { start: { code: 1, stdout: "", stderr: "could not find any workflows named rerail-canary.yml\n" } },
        "example-org/consumer-b": PASSING,
      },
      [CONSUMER_A, CONSUMER_B],
    );
    assert.deepEqual(
      entries.map((entry) => entry.verdict),
      [
        { result: "no result", reason: "no canary workflow (gh: could not find any workflows named rerail-canary.yml)" },
        { result: "passed", reason: "" },
      ],
    );
  });

  it("names the consumer by its label, never its repository, in a reason taken from gh", async () => {
    const stderr = "HTTP 404: Not Found (https://api.github.com/repos/example-org/consumer-a/actions/workflows/rerail-canary.yml/dispatches)";
    const { entries } = await canaries({ "example-org/consumer-a": { start: { code: 1, stdout: "", stderr } } });
    const { reason } = entries[0].verdict;
    assert.ok(reason.includes("Reviewer"), reason);
    assert.ok(!reason.includes("example-org") && !reason.includes("consumer-a"), reason);
  });

  it("gives no result when the started run is not found within 2 minutes", async () => {
    const { entries, calls } = await canaries({ "example-org/consumer-a": { listed: false } });
    assert.deepEqual(entries[0].verdict, { result: "no result", reason: "not found within 2 minutes" });
    assert.ok(!calls.some((call) => call[1] === "view"));
  });

  it("gives no result when the run does not finish within 45 minutes", async () => {
    const { entries } = await canaries({ "example-org/consumer-a": { status: { status: "in_progress", conclusion: "", url: "u" } } });
    assert.deepEqual(entries[0].verdict, { result: "no result", reason: "timed out after 45 minutes" });
  });

  it("gives no result for a successful run that uploaded no result", async () => {
    const { entries } = await canaries({ "example-org/consumer-a": {} });
    assert.equal(entries[0].verdict.result, "no result");
    assert.match(entries[0].verdict.reason, /no rerail-canary artifact/u);
  });
});

describe("redact", () => {
  it("replaces a consumer's repository, its name and any GitHub address with its label", () => {
    assert.equal(redact("see https://github.com/example-org/consumer-a/actions/runs/7 in example-org/consumer-a (consumer-a)", CONSUMER_A), "see Reviewer in Reviewer (Reviewer)");
  });
});

describe("requestIdOf", () => {
  it("differs per run attempt", () => {
    assert.equal(requestIdOf({ GITHUB_RUN_ID: "9", GITHUB_RUN_ATTEMPT: "2" }, 0), "9-2-0");
  });
});

describe("main", () => {
  function withIo(env, exec) {
    const printed = [];
    return { printed, io: { env, cwd: scratch, print: (line) => printed.push(line), exec, clock: fakeClock() } };
  }
  const setFile = () => {
    const path = join(scratch, "set.json");
    writeFileSync(path, JSON.stringify({ ...SET, hash: "abc123" }));
    return path;
  };

  it("says no consumers are configured, and exits 0", async () => {
    const { printed, io } = withIo({});
    assert.equal(await main(["run", "--set", setFile(), "--out", join(scratch, "none.json")], io), 0);
    assert.match(printed.join("\n"), /No consumers are configured/u);
  });

  it("writes and prints nothing that names a consumer's repository or links to its run", async () => {
    const out = join(scratch, "canaries.json");
    const { exec } = fakeExec({ "example-org/consumer-a": PASSING });
    const env = { RERAIL_CANARY_CONSUMERS: JSON.stringify([CONSUMER_A]), GITHUB_RUN_ID: "9", GITHUB_RUN_ATTEMPT: "1" };
    const { printed, io } = withIo(env, exec);
    assert.equal(await main(["run", "--set", setFile(), "--out", out], io), 0);
    const written = readFileSync(out, "utf8");
    assert.equal(JSON.parse(written).hash, "abc123");
    assert.equal(JSON.parse(written).entries[0].verdict.result, "passed");
    for (const text of [written, printed.join("\n")]) assert.ok(!text.includes("consumer-a") && !text.includes("https://github.com"), text);
  });

  describe("show", () => {
    /** npm for the set { core 0.2.4, react 0.1.13 }: what `show --core 0.2.4` resolves. */
    const npm = {
      view: async (name) =>
        ({
          "@neralabs/rerail": { "dist-tags": { latest: "0.2.3", next: "0.2.4" }, versions: { "0.2.3": {}, "0.2.4": {} } },
          "@neralabs/rerail-pack-react": { "dist-tags": { latest: "0.1.13", next: "0.1.13" }, versions: { "0.1.13": { peerDependencies: { "@neralabs/rerail": ">=0.2.0" } } } },
        })[name],
      packNames: async () => ["@neralabs/rerail-pack-react"],
    };
    const HASH = candidateSetHash({ core: "0.2.4", packs: { "@neralabs/rerail-pack-react": "0.1.13" } });
    const ENTRIES = [{ label: "Reviewer", requestId: "9-1-0", verdict: { result: "failed", reason: "ran core 0.2.3, not the candidate 0.2.4" } }];

    /** `show` with the record lookup and `gh run download` stubbed; what it printed and what it downloaded. */
    async function show({ record = async () => ({ refusals: [] }), download = { code: 0 } } = {}) {
      const printed = [];
      const downloads = [];
      const exec = async (args) => {
        downloads.push(args);
        if (download.code === 0) writeFileSync(join(args[args.indexOf("-D") + 1], "canaries.json"), JSON.stringify({ hash: HASH, entries: ENTRIES }));
        return { stdout: "", stderr: "", ...download };
      };
      const env = { GITHUB_REPOSITORY: "neralabs/rerail" };
      const code = await main(["show", "--core", "0.2.4"], { env, cwd: scratch, print: (line) => printed.push(line), exec, findRecord: record, ...npm });
      return { code, output: printed.join("\n"), downloads };
    }

    it("says there is no canary result for a set none was recorded for, and exits 0", async () => {
      const { code, output, downloads } = await show();
      assert.equal(code, 0);
      assert.ok(output.includes(`No canary result for this set (${HASH}).`), output);
      assert.equal(downloads.length, 0);
    });

    it("prints the results recorded for the set, from the run the record lookup accepted", async () => {
      const looked = [];
      const record = async (name) => {
        looked.push(name);
        return { pass: { workflow_run: { id: 80 } }, refusals: ["run 90: a run on feature, not main or a release tag"] };
      };
      const { code, output, downloads } = await show({ record });
      assert.equal(code, 0);
      assert.deepEqual(looked, [`journeys-canaries-${HASH}`]);
      assert.ok(downloads[0].includes("80") && !downloads[0].includes("90"), downloads[0].join(" "));
      assert.ok(output.includes("**Reviewer**: failed — ran core 0.2.3, not the candidate 0.2.4"), output);
    });

    it("says it could not read the results when the lookup fails, and exits 0", async () => {
      const { code, output } = await show({ record: async () => { throw new Error("GET https://api.github.test answered 502"); } });
      assert.equal(code, 0);
      assert.ok(output.includes("Could not read the canary results: GET https://api.github.test answered 502"), output);
    });

    it("says it could not read the results when the download fails, and exits 0", async () => {
      const { code, output } = await show({ record: async () => ({ pass: { workflow_run: { id: 80 } }, refusals: [] }), download: { code: 1, stderr: "artifact expired" } });
      assert.equal(code, 0);
      assert.ok(output.includes("Could not read the canary results: gh run download: artifact expired"), output);
    });
  });

  it("refuses an unknown command with the usage, exit 2", async () => {
    const { printed, io } = withIo({});
    assert.equal(await main(["repositories"], io), 2);
    assert.match(printed.join("\n"), /usage:/u);
  });
});
