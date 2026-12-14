// scripts/deps/sync-pins.mjs: the files that pin a version in step with a dependency, and bringing them back in step.

import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";
import {
  actionFiles,
  ompHostPin,
  pinDrift,
  REVIEWER_CALLERS,
  reviewerPin,
  unpinnedUses,
  withAstGrepReference,
  withOmpHostPin,
  withReviewerRef,
} from "../../scripts/deps/sync-pins.mjs";

const hex = (c) => c.repeat(64);
const ompHost = (version, digests) =>
  [
    'import { createHash } from "node:crypto";',
    "",
    `const version = "${version}";`,
    "// Published release digests, pinned with the SDK rather than trusted at download time.",
    "const digests = {",
    ...Object.entries(digests).map(([asset, digest]) => `  "${asset}": "${digest}",`),
    "};",
    "",
    "function confinedPath() {}",
    "",
  ].join("\n");
const test = (version) => `const cli = "ast-grep";\nconst UPSTREAM_VERSION = "${version}";\n`;
const commitA = "a".repeat(40);
const commitB = "b".repeat(40);
const reviewer = (uses, ref, comment = " # v0.2.0", called = "review.yml") =>
  [
    "jobs:",
    "  reviewer:",
    `    uses: neralabs/reviewer/.github/workflows/${called}@${uses}${comment}`,
    "    with:",
    `      reviewer_ref: ${ref}`,
    "      allow_approve: false",
    "",
  ].join("\n");
const [reviewCaller, taskCaller, checkCaller] = REVIEWER_CALLERS;
const taskWorkflow = (uses, ref, comment = " # v0.2.0") => reviewer(uses, ref, comment, "task.yml");
const checkWorkflow = (uses, ref, comment = " # v0.2.0") => reviewer(uses, ref, comment, "check.yml");
const files = ({ sdk = "18.12.2", cli = "0.51.0", host = sdk, reference = cli, uses = commitA, ref = uses, taskUses = commitA, taskRef = taskUses, checkUses = commitA, checkRef = checkUses } = {}) => ({
  manifest: { devDependencies: { "@oh-my-pi/pi-coding-agent": sdk, "@ast-grep/cli": cli } },
  ompHost: ompHost(host, { "omp-darwin-arm64": hex("a") }),
  differentialTest: test(reference),
  reviewerCallers: {
    [reviewCaller.file]: reviewer(uses, ref),
    [taskCaller.file]: taskWorkflow(taskUses, taskRef),
    [checkCaller.file]: checkWorkflow(checkUses, checkRef),
  },
});

describe("pinDrift", () => {
  it("passes when every pin follows package.json", () => {
    expect(pinDrift(files())).toEqual([]);
  });

  it("names each pin a bump left behind: the OMP host and the ast-grep reference", () => {
    expect(pinDrift(files({ host: "18.0.4", reference: "0.45.3" }))).toEqual([
      { file: "scripts/host/install-omp-host.mjs", pin: "OMP host", has: "18.0.4", wants: "18.12.2" },
      {
        file: "test/engine/code-rule/code-rule-dsl-upstream-differential.test.ts",
        pin: "ast-grep reference",
        has: "0.45.3",
        wants: "0.51.0",
      },
    ]);
  });

  it("refuses a range in package.json, which no pin can follow", () => {
    expect(() => pinDrift(files({ sdk: "^18.12.2" }))).toThrow(/must be an exact version/u);
  });

  it("names a reviewer_ref left behind when Dependabot moved the reviewer's uses: commit", () => {
    expect(pinDrift(files({ uses: commitB, ref: commitA }))).toEqual([
      { file: ".github/workflows/reviewer.yml", pin: "reviewer_ref", has: commitA, wants: commitB },
    ]);
  });

  it("names release-prep.yml's reviewer_ref left behind too: Dependabot's reviewer group moves both uses: lines", () => {
    expect(pinDrift(files({ taskUses: commitB, taskRef: commitA }))).toEqual([
      { file: ".github/workflows/release-prep.yml", pin: "reviewer_ref", has: commitA, wants: commitB },
    ]);
  });

  it("names reviewer-check.yml's reviewer_ref left behind too", () => {
    expect(pinDrift(files({ checkUses: commitB, checkRef: commitA }))).toEqual([
      { file: ".github/workflows/reviewer-check.yml", pin: "reviewer_ref", has: commitA, wants: commitB },
    ]);
  });

  it("refuses a reviewer workflow pinned by tag, which a tag move would change under it", () => {
    const pinned = (text, file = reviewCaller.file) => ({ ...files(), reviewerCallers: { ...files().reviewerCallers, [file]: text } });
    expect(() => pinDrift(pinned(reviewer("v0.1.0", "v0.1.0", "")))).toThrow(/full commit SHA/u);
    expect(() => pinDrift(pinned(taskWorkflow("v0.1.0", "v0.1.0"), taskCaller.file))).toThrow(/release-prep\.yml.*full commit SHA/u);
    expect(() => pinDrift(pinned(checkWorkflow("v0.1.0", "v0.1.0"), checkCaller.file))).toThrow(/reviewer-check\.yml.*full commit SHA/u);
  });

  it("asks each versioned caller's pin for its version comment, and lets an unversioned caller go without one", () => {
    expect(() => reviewerPin(reviewer(commitA, commitA, ""), reviewCaller)).toThrow(/# vX\.Y\.Z/u);
    expect(() => reviewerPin(taskWorkflow(commitA, commitA, ""), taskCaller)).toThrow(/# vX\.Y\.Z/u);
    expect(() => reviewerPin(checkWorkflow(commitA, commitA, ""), checkCaller)).toThrow(/reviewer-check\.yml.*# vX\.Y\.Z/u);
    expect(reviewerPin(taskWorkflow(commitA, commitA, " # v0.3.0"), taskCaller)).toEqual({ uses: commitA, ref: commitA });
  });

  it("matches the called workflow's name literally, every dot in it included", () => {
    const caller = { file: ".github/workflows/next.yml", called: "task.v2.yml", versioned: false };
    expect(reviewerPin(reviewer(commitA, commitA, "", "task.v2.yml"), caller)).toEqual({ uses: commitA, ref: commitA });
    expect(() => reviewerPin(reviewer(commitA, commitA, "", "task.v2-yml"), caller)).toThrow(/full commit SHA/u);
  });
});

describe("withOmpHostPin", () => {
  const pinned = { "omp-darwin-arm64": hex("a"), "omp-linux-x64": hex("b") };

  it("sets the version and each pinned asset's digest, keeps the asset set and everything else", () => {
    const next = withOmpHostPin(ompHost("18.0.4", pinned), "18.12.2", {
      "omp-darwin-arm64": hex("c"),
      "omp-linux-x64": hex("d"),
      "omp-windows-arm64.exe": hex("e"),
    });
    expect(next).toBe(ompHost("18.12.2", { "omp-darwin-arm64": hex("c"), "omp-linux-x64": hex("d") }));
    expect(ompHostPin(next)).toEqual({ version: "18.12.2", digests: { "omp-darwin-arm64": hex("c"), "omp-linux-x64": hex("d") } });
  });

  it("refuses a release with no digest for a pinned asset, rather than pinning less", () => {
    expect(() => withOmpHostPin(ompHost("18.0.4", pinned), "18.12.2", { "omp-darwin-arm64": hex("c") })).toThrow(
      "OMP 18.12.2's release has no SHA-256 digest for omp-linux-x64",
    );
  });
});

describe("withAstGrepReference", () => {
  it("sets the differential test's reference version", () => {
    expect(withAstGrepReference(test("0.45.3"), "0.51.0")).toBe(test("0.51.0"));
  });
});

describe("withReviewerRef", () => {
  it("sets reviewer_ref to the commit and leaves the uses: line alone", () => {
    const next = withReviewerRef(reviewer(commitB, commitA), commitB, reviewCaller);
    expect(next).toBe(reviewer(commitB, commitB));
    expect(reviewerPin(next, reviewCaller)).toEqual({ uses: commitB, ref: commitB });
  });

  it("sets release-prep.yml's reviewer_ref the same way", () => {
    expect(withReviewerRef(taskWorkflow(commitB, commitA), commitB, taskCaller)).toBe(taskWorkflow(commitB, commitB));
  });

  it("sets reviewer-check.yml's reviewer_ref the same way", () => {
    expect(withReviewerRef(checkWorkflow(commitB, commitA), commitB, checkCaller)).toBe(checkWorkflow(commitB, commitB));
  });
});

describe("unpinnedUses", () => {
  const sha = "3d3c42e5aac5ba805825da76410c181273ba90b1";
  const workflow = (...steps) => ["permissions:", "  statuses: read", "jobs:", "  a:", "    steps:", ...steps, ""].join("\n");

  it("passes a step pinned to a full commit SHA, with or without its version comment, and a local action", async () => {
    const files = {
      ".github/workflows/ci.yml": workflow(
        `      - uses: actions/checkout@${sha} # v7.0.1`,
        "      - name: Save the cache",
        `        uses: actions/cache/save@${sha}`,
        `      - uses: "actions/setup-node@${sha}"`,
        "      - uses: ./.github/actions/node-deps",
        "      # uses: actions/checkout@v7 (a comment)",
        "      - run: |",
        "          echo 'uses: actions/checkout@v7 is text in a script, no step'",
      ),
      ".github/actions/lfs/action.yml": `runs:\n  using: composite\n  steps:\n    - uses: actions/cache@${sha} # v6.1.0\n`,
    };
    expect(await unpinnedUses(files)).toEqual([]);
  });

  it("names each step on a tag, a branch, a short SHA or a Docker image, with its file and line", async () => {
    const files = {
      ".github/workflows/release.yml": workflow(
        "      - name: Checkout repository",
        "        uses: actions/checkout@v7",
        "      - uses: actions/upload-artifact@main # v7",
        `      - 'uses': actions/cache@${sha.slice(0, 12)}`,
        "      - uses: docker://alpine:3.20",
        "      - uses:",
      ),
    };
    expect(await unpinnedUses(files)).toEqual([
      { file: ".github/workflows/release.yml", line: 7, uses: "actions/checkout@v7" },
      { file: ".github/workflows/release.yml", line: 8, uses: "actions/upload-artifact@main" },
      { file: ".github/workflows/release.yml", line: 9, uses: `actions/cache@${sha.slice(0, 12)}` },
      { file: ".github/workflows/release.yml", line: 10, uses: "docker://alpine:3.20" },
      { file: ".github/workflows/release.yml", line: 11, uses: "" },
    ]);
  });

  it("names a step whose uses is written in any other YAML form: a flow mapping, a space before the colon", async () => {
    const files = {
      ".github/workflows/flow.yml": workflow(
        "      - { uses: actions/checkout@v7 }",
        "      - name: Spaced",
        "        uses : actions/cache@v6",
        `      - {name: Quoted, "uses": "actions/setup-node@v7"}`,
      ),
      ".github/actions/flow/action.yml": "runs: {using: composite, steps: [{uses: actions/cache@main}]}\n",
    };
    expect(await unpinnedUses(files)).toEqual([
      { file: ".github/workflows/flow.yml", line: 6, uses: "actions/checkout@v7" },
      { file: ".github/workflows/flow.yml", line: 8, uses: "actions/cache@v6" },
      { file: ".github/workflows/flow.yml", line: 9, uses: "actions/setup-node@v7" },
      { file: ".github/actions/flow/action.yml", line: 1, uses: "actions/cache@main" },
    ]);
  });

  it("refuses a file YAML cannot parse rather than pass it unread", async () => {
    await expect(unpinnedUses({ ".github/workflows/bad.yml": "jobs:\n  a: [\n" })).rejects.toThrow(/bad\.yml: not YAML/u);
  });

  it("finds every uses: in this repository's workflows and composite actions pinned", async () => {
    const files = actionFiles(resolve(dirname(fileURLToPath(import.meta.url)), "..", ".."));
    expect(Object.keys(files)).toContain(".github/workflows/release.yml");
    expect(Object.keys(files)).toContain(".github/actions/lfs/action.yml");
    expect(await unpinnedUses(files)).toEqual([]);
  });
});
