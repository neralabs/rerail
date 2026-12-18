// Multi-repo downstream canary dispatch parsing, validation, deduplication, and dispatch fan-out
// (scripts/release/candidates/canary-dispatch.mjs). No network.

import { mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterAll, describe, expect, it } from "vitest";
import { dispatchTargets, main, NO_TARGETS_WARNING, overtakenNotice, parseCanaryDispatchTargets } from "../../scripts/release/candidates/canary-dispatch.mjs";
import { removeFolderSync } from "../support/platform/remove-folder.ts";

const scratch = mkdtempSync(join(tmpdir(), "canary-dispatch-"));
afterAll(() => removeFolderSync(scratch));

describe("parseCanaryDispatchTargets", () => {
  it.each([
    ["undefined", undefined],
    ["null", null],
    ["empty string", ""],
    ["whitespace and empty separators", " , \n\r\n ,  "],
  ])("returns empty repos and targets for %s", (_label, raw) => {
    expect(parseCanaryDispatchTargets(raw)).toEqual({ repos: [], targets: [] });
  });

  it("parses comma-separated, newline-separated, and mixed targets with whitespace and blank lines", () => {
    const comma = parseCanaryDispatchTargets("consumer-a/deploy.yml, consumer-b/update.yaml");
    expect(comma).toEqual({
      repos: ["consumer-a", "consumer-b"],
      targets: [
        { repo: "consumer-a", workflow: "deploy.yml", spec: "consumer-a/deploy.yml" },
        { repo: "consumer-b", workflow: "update.yaml", spec: "consumer-b/update.yaml" },
      ],
    });

    const newline = parseCanaryDispatchTargets("\n  consumer-a/deploy.yml  \n\n  app-one/build.yml\r\n");
    expect(newline).toEqual({
      repos: ["consumer-a", "app-one"],
      targets: [
        { repo: "consumer-a", workflow: "deploy.yml", spec: "consumer-a/deploy.yml" },
        { repo: "app-one", workflow: "build.yml", spec: "app-one/build.yml" },
      ],
    });

    const mixed = parseCanaryDispatchTargets("consumer-a/deploy.yml, \n consumer-b/update.yml\nconsumer-a/image.yml,");
    expect(mixed).toEqual({
      repos: ["consumer-a", "consumer-b"],
      targets: [
        { repo: "consumer-a", workflow: "deploy.yml", spec: "consumer-a/deploy.yml" },
        { repo: "consumer-b", workflow: "update.yml", spec: "consumer-b/update.yml" },
        { repo: "consumer-a", workflow: "image.yml", spec: "consumer-a/image.yml" },
      ],
    });
  });

  it("deduplicates identical targets and repo names while preserving first-seen order", () => {
    const parsed = parseCanaryDispatchTargets(
      "consumer-b/update.yml, consumer-a/deploy.yml, consumer-b/update.yml, consumer-a/image.yml, consumer-b/smoke.yml",
    );
    expect(parsed.repos).toEqual(["consumer-b", "consumer-a"]);
    expect(parsed.targets).toEqual([
      { repo: "consumer-b", workflow: "update.yml", spec: "consumer-b/update.yml" },
      { repo: "consumer-a", workflow: "deploy.yml", spec: "consumer-a/deploy.yml" },
      { repo: "consumer-a", workflow: "image.yml", spec: "consumer-a/image.yml" },
      { repo: "consumer-b", workflow: "smoke.yml", spec: "consumer-b/smoke.yml" },
    ]);
  });

  it.each([
    ["missing slash", "consumer-a"],
    ["path traversal repo", "../deploy.yml"],
    ["path traversal in workflow", "consumer-a/..yml"],
    ["double dot inside name", "consumer-a/foo..bar.yml"],
    ["current-directory repo", "./deploy.yml"],
    ["leading slash", "/consumer-a/deploy.yml"],
    ["trailing slash", "consumer-a/deploy.yml/"],
    ["extra slash", "a/b/c.yml"],
    ["non-yaml extension", "consumer-a/deploy.sh"],
    ["bare yaml extension", "consumer-a/.yml"],
    ["query string", "consumer-a/deploy.yml?ref=main"],
    ["fragment", "consumer-a/deploy.yml#top"],
    ["embedded whitespace", "consumer-a/deploy now.yml"],
    ["shell metacharacter semicolon", "consumer-a/deploy.yml;id"],
    ["shell metacharacter command substitution", "consumer-a/$(id).yml"],
  ])("rejects invalid entry (%s): %s", (_label, badEntry) => {
    expect(() => parseCanaryDispatchTargets(`consumer-a/ok.yml, ${badEntry}`)).toThrow(badEntry);
  });
});

describe("dispatchTargets", () => {
  it("dispatches every target with injection-proof gh argv arrays and writes step summaries", () => {
    const calls = [];
    const logs = [];
    const summaryPath = join(scratch, "summary-ok.md");
    writeFileSync(summaryPath, "");

    const { targets } = parseCanaryDispatchTargets("consumer-a/deploy.yml, consumer-b/update.yaml");
    const result = dispatchTargets({
      owner: "example-org",
      version: "0.3.1-canary.42",
      targets,
      run: (command, args) => calls.push({ command, args }),
      log: (line) => logs.push(line),
      errorLog: () => {},
      summaryPath,
    });

    expect(result.dispatched).toEqual(targets);
    expect(result.failures).toEqual([]);
    expect(calls).toEqual([
      {
        command: "gh",
        args: [
          "api",
          "--method",
          "POST",
          "repos/example-org/consumer-a/actions/workflows/deploy.yml/dispatches",
          "-f",
          "ref=main",
          "-f",
          "inputs[rerail_version]=0.3.1-canary.42",
        ],
      },
      {
        command: "gh",
        args: [
          "api",
          "--method",
          "POST",
          "repos/example-org/consumer-b/actions/workflows/update.yaml/dispatches",
          "-f",
          "ref=main",
          "-f",
          "inputs[rerail_version]=0.3.1-canary.42",
        ],
      },
    ]);
    expect(logs).toEqual([
      "Dispatched example-org/consumer-a/deploy.yml for 0.3.1-canary.42",
      "Dispatched example-org/consumer-b/update.yaml for 0.3.1-canary.42",
    ]);
    expect(readFileSync(summaryPath, "utf8")).toBe(
      "Dispatched `example-org/consumer-a/deploy.yml` for `0.3.1-canary.42`.\n"
      + "Dispatched `example-org/consumer-b/update.yaml` for `0.3.1-canary.42`.\n",
    );
  });

  it("attempts all targets even when earlier targets fail and throws a combined summary of all failures", () => {
    const attempted = [];
    const errors = [];
    const { targets } = parseCanaryDispatchTargets("consumer-a/deploy.yml, consumer-b/update.yml, app-one/build.yml");

    expect(() =>
      dispatchTargets({
        owner: "example-org",
        version: "0.3.1-canary.42",
        targets,
        run: (_command, args) => {
          const endpoint = args[3];
          attempted.push(endpoint);
          if (endpoint.includes("consumer-a/")) {
            const err = new Error("Command failed");
            err.stderr = "HTTP 404: Not Found";
            throw err;
          }
          if (endpoint.includes("app-one/")) {
            throw new Error("HTTP 403: Resource not accessible by integration");
          }
        },
        log: () => {},
        errorLog: (line) => errors.push(line),
        summaryPath: "",
      }),
    ).toThrow(/Failed to dispatch 2 of 3 canary target\(s\):[\s\S]*example-org\/consumer-a\/deploy\.yml: HTTP 404: Not Found[\s\S]*example-org\/app-one\/build\.yml: HTTP 403: Resource not accessible by integration/u);

    expect(attempted).toEqual([
      "repos/example-org/consumer-a/actions/workflows/deploy.yml/dispatches",
      "repos/example-org/consumer-b/actions/workflows/update.yml/dispatches",
      "repos/example-org/app-one/actions/workflows/build.yml/dispatches",
    ]);
    expect(errors).toHaveLength(2);
  });
});

describe("canary-dispatch.mjs CLI", () => {
  it("parse writes the deduplicated repos and the target count to GITHUB_OUTPUT, and warns of nothing", () => {
    const outputFile = join(scratch, "github-output-nonempty.txt");
    const summaryFile = join(scratch, "summary-nonempty.md");
    writeFileSync(outputFile, "");
    writeFileSync(summaryFile, "");
    const printed = [];

    const code = main(["parse"], {
      env: {
        CANARY_DISPATCH_TARGETS: "consumer-a/deploy.yml, consumer-b/update.yml, consumer-a/image.yml",
        GITHUB_OUTPUT: outputFile,
        GITHUB_STEP_SUMMARY: summaryFile,
      },
      print: (line) => printed.push(line),
      error: () => {},
    });

    expect(code).toBe(0);
    expect(readFileSync(outputFile, "utf8")).toBe("repos=consumer-a,consumer-b\ncount=3\n");
    expect({ printed, summary: readFileSync(summaryFile, "utf8") }).toEqual({ printed: [], summary: "" });
  });

  it.each([
    ["unset", undefined],
    ["empty", ""],
    ["separators only", " , \n "],
  ])("parse with CANARY_DISPATCH_TARGETS %s writes count=0, exits 0, and warns in the log and the step summary, naming the variable", (_label, raw) => {
    const outputFile = join(scratch, `github-output-empty-${_label}.txt`);
    const summaryFile = join(scratch, `summary-empty-${_label}.md`);
    writeFileSync(outputFile, "");
    writeFileSync(summaryFile, "");
    const printed = [];

    const code = main(["parse"], {
      env: { ...(raw === undefined ? {} : { CANARY_DISPATCH_TARGETS: raw }), GITHUB_OUTPUT: outputFile, GITHUB_STEP_SUMMARY: summaryFile },
      print: (line) => printed.push(line),
      error: () => {},
    });

    expect(code).toBe(0);
    expect(readFileSync(outputFile, "utf8")).toBe("repos=\ncount=0\n");
    expect(NO_TARGETS_WARNING).toContain("CANARY_DISPATCH_TARGETS");
    expect({ printed, summary: readFileSync(summaryFile, "utf8") }).toEqual({
      printed: [`::warning::${NO_TARGETS_WARNING}`],
      summary: `${NO_TARGETS_WARNING}\n`,
    });
  });

  it("dispatch dispatches every target the environment lists", () => {
    const calls = [];
    const code = main(["dispatch"], {
      env: {
        CANARY_DISPATCH_TARGETS: "consumer-a/deploy.yml\nconsumer-b/update.yml",
        GITHUB_REPOSITORY_OWNER: "example-org",
        VERSION: "0.3.1-canary.9",
      },
      print: () => {},
      error: () => {},
      run: (command, args) => calls.push({ command, args }),
    });
    expect(code).toBe(0);
    expect(calls).toHaveLength(2);
  });

  // A re-run of an older run whose journeys failed at first must not send its canary after a newer run's.
  it("dispatch sends nothing, warning why, once npm's canary is newer than the version it would send", () => {
    const summaryFile = join(scratch, "summary-overtaken.md");
    writeFileSync(summaryFile, "");
    const printed = [];
    const calls = [];
    const env = { CANARY_DISPATCH_TARGETS: "consumer-a/deploy.yml", GITHUB_REPOSITORY_OWNER: "example-org", VERSION: "0.3.3-canary.4", CANARY: "0.3.3-canary.5", GITHUB_STEP_SUMMARY: summaryFile };
    const code = main(["dispatch"], { env, print: (line) => printed.push(line), error: () => {}, run: (command, args) => calls.push({ command, args }) });
    expect(code).toBe(0);
    expect(calls).toEqual([]);
    const notice = overtakenNotice("0.3.3-canary.4", "0.3.3-canary.5");
    expect(notice).toContain("npm's canary is now 0.3.3-canary.5");
    expect({ printed, summary: readFileSync(summaryFile, "utf8") }).toEqual({ printed: [`::warning::${notice}`], summary: `${notice}\n` });
  });

  it.each([
    ["the same canary", "0.3.3-canary.4", "0.3.3-canary.4"],
    ["the release the packs ship beside, newer than the canary", "0.3.3", "0.3.3-canary.4"],
    ["no canary on npm", "0.3.3-canary.1", ""],
  ])("dispatch sends the notice when npm's canary is %s", (_label, version, canary) => {
    const calls = [];
    const code = main(["dispatch"], { env: { CANARY_DISPATCH_TARGETS: "consumer-a/deploy.yml", GITHUB_REPOSITORY_OWNER: "example-org", VERSION: version, CANARY: canary }, print: () => {}, error: () => {}, run: (command, args) => calls.push({ command, args }) });
    expect(code).toBe(0);
    expect(calls).toHaveLength(1);
  });

  // decision 0808: a canary whose journeys did not pass stays on npm's canary tag and reaches no one downstream.
  it.each([
    ["failure", "failed"],
    ["cancelled", "were cancelled"],
    ["skipped", "did not run"],
  ])("withhold, after journeys that came to %s, fails saying the canary is published but not sent downstream, linking the run", (result, said) => {
    const summaryFile = join(scratch, `summary-withheld-${result}.md`);
    writeFileSync(summaryFile, "");
    const printed = [];
    const calls = [];
    const code = main(["withhold"], {
      env: {
        CANARY_DISPATCH_TARGETS: "consumer-a/deploy.yml",
        VERSION: "0.3.3-canary.4",
        JOURNEYS: result,
        RUN_URL: "https://github.test/neralabs/rerail/actions/runs/7",
        REVIEW_URL: result === "failure" ? "https://github.test/neralabs/rerail/actions/runs/7/artifacts/9" : "",
        GITHUB_STEP_SUMMARY: summaryFile,
      },
      print: (line) => printed.push(line),
      error: () => {},
      run: (command, args) => calls.push({ command, args }),
    });
    const review = result === "failure" ? " [Journey review](https://github.test/neralabs/rerail/actions/runs/7/artifacts/9)." : "";
    const summary = `Canary \`0.3.3-canary.4\` is published on npm under \`canary\`, but not sent downstream: the release journeys on it ${said}. [Journeys run](https://github.test/neralabs/rerail/actions/runs/7).${review}`;
    expect(code).toBe(1);
    expect(calls).toEqual([]);
    expect({ printed, summary: readFileSync(summaryFile, "utf8") }).toEqual({ printed: [`::error::${summary}`], summary: `${summary}\n` });
  });

  it("returns exit code 2 for an unknown command", () => {
    const errors = [];
    const code = main(["bogus"], {
      env: {},
      print: () => {},
      error: (line) => errors.push(line),
    });
    expect(code).toBe(2);
    expect(errors.join("\n")).toContain("unknown command bogus");
  });
});
