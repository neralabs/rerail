// The release workflows' guards that live in their YAML, where no script can hold them: what a release tag publishes
// to, the order its seven packages are packed and published in (docs/release.md, "Engine packages"), and what may move
// `latest` (docs/release.md, "Promoting"), and where the release-prep agent's token, model and tools end
// (docs/release.md, "Release pull request").

import { readdirSync, readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";
import { parse } from "yaml";
import { GATE_JOB, PUBLISHING_JOBS } from "../../scripts/release/candidates/canary-supersede.mjs";
import { CANDIDATE_CHANNELS } from "../../scripts/release/candidates/candidate-set.mjs";
import { RECORD_JOB, RECORDING_WORKFLOWS } from "../../scripts/release/candidates/journeys-record.mjs";
import { TRACK_JOB } from "../../scripts/release/candidates/nightly-issue.mjs";
import { NPM_SERVE_WAIT_MS } from "../../scripts/release/dist-tags.mjs";

const WORKFLOWS = join(dirname(fileURLToPath(import.meta.url)), "..", "..", ".github", "workflows");
const workflow = (name) => parse(readFileSync(join(WORKFLOWS, name), "utf8"));
const runs = (steps, text) => steps.findIndex((step) => String(step.run ?? "").includes(text));
/** The folder package.yml packs the seven tarballs into and uploads. */
const PACKED = "${{ runner.temp }}/rerail-package";

describe("package.yml", () => {
  const { jobs, on } = workflow("package.yml");
  const steps = jobs.package.steps;

  it("packs all six engine packages, then core against them, and checks the tarball before anything installs it", () => {
    const engines = runs(steps, "scripts/release/engine/packages.mjs pack");
    const core = runs(steps, "npm pack");
    const check = runs(steps, "scripts/release/shrinkwrap-pack.mjs check");
    const smoke = runs(steps, "npm install --prefix");
    expect(engines).toBeGreaterThan(steps.findIndex((step) => step.name === "Download native engines"));
    expect(steps[engines].run).toBe('node scripts/release/engine/packages.mjs pack --all --out "$RUNNER_TEMP/rerail-package"');
    expect(core).toBeGreaterThan(engines);
    expect(check).toBeGreaterThan(core);
    expect(smoke).toBeGreaterThan(check);
    // One folder throughout: the pins come from its manifest, and the check hashes its tarballs.
    for (const index of [core, check, smoke]) expect(steps[index].env.RERAIL_ENGINE_PACKAGES, steps[index].name).toBe(PACKED);
    expect(steps[core].run).toContain('npm pack --json --pack-destination "$RERAIL_ENGINE_PACKAGES"');
    expect(steps[check].run).toBe('node scripts/release/shrinkwrap-pack.mjs check "$RERAIL_ENGINE_PACKAGES/$PACKAGE_TARBALL"');
  });

  it("installs core together with the runner's engine package, since core's tarball alone installs with no engine", () => {
    const smoke = steps[runs(steps, "npm install --prefix")].run;
    expect(smoke).toContain('npm install --prefix "$smoke_directory" "$RERAIL_ENGINE_PACKAGES/$PACKAGE_TARBALL" "$RERAIL_ENGINE_PACKAGES/$engine_tarball"');
    expect(smoke).toContain("enginePackageFor().name");
    expect(smoke.indexOf("npm install --prefix")).toBeLessThan(smoke.indexOf("nativeHealth().ok"));
    expect(smoke).toContain('compgen -G "$installed/native/*.node"');
  });

  it("uploads the seven tarballs and the manifest as one artifact, and still names core's tarball for the workflows that call it", () => {
    const upload = steps.at(-1);
    expect(upload.with).toMatchObject({ name: "rerail-package", path: PACKED, "if-no-files-found": "error" });
    expect(jobs.package.outputs.tarball).toBe("${{ steps.packed-package.outputs.tarball }}");
    expect(on.workflow_call.outputs.tarball.value).toBe("${{ jobs.package.outputs.tarball }}");
  });

  it("packs a build of main at the version its caller gives, set with gitHead before anything is built or packed", () => {
    expect(on.workflow_call.inputs.version).toMatchObject({ required: false, default: "", type: "string" });
    const stamp = runs(steps, "main-build.mjs stamp");
    expect(steps[stamp].if).toBe("inputs.version != ''");
    expect(steps[stamp].env.VERSION).toBe("${{ inputs.version }}");
    expect(steps[stamp].env.COMMIT).toBe("${{ github.sha }}");
    expect(steps[stamp].run).toBe('node scripts/release/candidates/main-build.mjs stamp --version "$VERSION" --commit "$COMMIT"');
    expect(stamp).toBeGreaterThan(runs(steps, "npm ci"));
    expect(stamp).toBeLessThan(runs(steps, "npm run build:clean"));
  });

  it("builds the debug kernels tool once per OS in kernels-tool and never runs cargo build inside kernels", () => {
    const { "kernels-tool": tool, kernels } = jobs;
    expect(tool.permissions).toEqual({ contents: "read", actions: "read" });
    expect(tool.strategy.matrix.include).toHaveLength(3);
    for (const entry of tool.strategy.matrix.include) {
      expect(entry.package).toBeUndefined();
    }
    expect(runs(tool.steps, "cargo build --bin rerail-engine")).toBeGreaterThan(-1);

    expect(kernels.needs).toEqual(["kernels-tool"]);
    expect(kernels.permissions).toEqual({ contents: "read", actions: "read" });
    expect(runs(kernels.steps, "cargo build")).toBe(-1);
    expect(kernels.steps.filter((step) => String(step.uses ?? "").startsWith("dtolnay/rust-toolchain@"))).toEqual([]);
    expect(kernels.steps.filter((step) => step.uses === "./.github/actions/lfs")).toEqual([]);
    const kernelReuse = kernels.steps.filter((step) => step.uses === "./.github/actions/kernels-artifact");
    expect(kernelReuse.map((step) => step.with.mode).sort()).toEqual(["find", "upload"]);
    for (const step of kernelReuse) {
      expect(String(step.if ?? ""), step.name ?? step.id).toMatch(/^inputs\.reuse-engines(\s*&&\s|$)/u);
      expect(String(step.if ?? ""), step.name ?? step.id).not.toContain("||");
    }
  });

  it("skips Rust toolchain setup in native when both engine and tray hit, and gates tray build on tray miss", () => {
    const nativeSteps = jobs.native.steps;
    const readToolchain = nativeSteps.find((step) => step.id === "rust-toolchain");
    const installToolchain = nativeSteps.find((step) => String(step.uses ?? "").startsWith("dtolnay/rust-toolchain@"));
    const buildTray = nativeSteps[runs(nativeSteps, "scripts/build/release-tray.mjs")];
    expect(readToolchain.if).toBe("steps.engine.outputs.hit != 'true' || steps.tray.outputs.hit != 'true'");
    expect(installToolchain.if).toBe("steps.engine.outputs.hit != 'true' || steps.tray.outputs.hit != 'true'");
    expect(buildTray.if).toBe("steps.tray.outputs.hit != 'true'");
  });
});

describe("release.yml", () => {
  const { jobs } = workflow("release.yml");

  it("publishes a release tag through releaseChannel, so a plain version goes to next", () => {
    const derive = jobs.metadata.steps.find((step) => step.id === "release-channel");
    expect(derive.run).toContain("releaseChannel(");
    expect(derive.run).not.toContain('?? "latest"');
  });

  // decision 0808: `next` holds only a core a canary carried through the journeys, and a person approved.
  it("publishes to next only once a canary of the same core passed the release journeys, checked before the publish waits for its approval", () => {
    const gate = jobs["canary-journeys"];
    expect(gate.needs).toBe("metadata");
    expect(gate.environment).toBeUndefined();
    expect(gate.permissions).toEqual({ contents: "read", actions: "read" });
    // Every canary's commit is in main's history, which the comparison reads.
    expect(gate.steps.find((step) => String(step.uses ?? "").startsWith("actions/checkout@")).with).toEqual({ "fetch-depth": 0, "persist-credentials": false });
    const check = gate.steps.at(-1);
    expect(check.run).toBe('node scripts/release/candidates/journeys-record.mjs canary --version "$VERSION" --commit "$GITHUB_SHA"');
    expect(check.env).toEqual({ GH_TOKEN: "${{ github.token }}", VERSION: "${{ needs.metadata.outputs.version }}" });
    // Only a release to next needs it: a beta, or a run that publishes nothing, passes the job with its steps skipped.
    for (const step of gate.steps) expect(step.if, step.name).toBe("needs.metadata.outputs.channel == 'next'");
    expect(jobs.publish.needs).toContain("canary-journeys");
    expect(jobs.publish.environment).toBe("release");
  });

  it("refuses, in the publish job itself, a version that would move its channel back, since a re-run reuses metadata's outputs", () => {
    const steps = jobs.publish.steps;
    const refusal = runs(steps, "publishRefusal(");
    expect(refusal).toBeGreaterThan(-1);
    // Before the first of the seven publishes, which is an engine package's.
    expect(refusal).toBeLessThan(runs(steps, "engine/release.mjs publish"));
    expect(refusal).toBeLessThan(runs(steps, "npm publish"));
  });

  it("publishes the six engine packages and reads them back before core, so core is never on npm ahead of an engine it pins", () => {
    const steps = jobs.publish.steps;
    const engines = runs(steps, "engine/release.mjs publish");
    const core = runs(steps, "npm publish");
    expect(engines).toBeGreaterThan(-1);
    expect(core).toBeGreaterThan(engines);
    // The one `npm publish` the workflow spells is core's; the script publishes the engine packages and reads them back.
    expect(steps.filter((step) => String(step.run ?? "").includes("npm publish"))).toHaveLength(1);
    expect(steps[engines].run).toBe("node scripts/release/engine/release.mjs publish release");
    expect(steps[core].env.PACKAGE_TARBALL).toBe("release/${{ needs.package.outputs.tarball }}");
    expect(steps[engines].env).toEqual({ RELEASE_CHANNEL: "${{ needs.metadata.outputs.channel }}", RELEASE_VERSION: "${{ needs.metadata.outputs.version }}" });
    // Core's publish runs only when the step before it succeeded: nothing lets it run past a failed read-back.
    for (const step of steps.slice(engines)) {
      expect(step.if, step.name).toBeUndefined();
      expect(step["continue-on-error"], step.name).toBeUndefined();
    }
    expect(jobs.publish["continue-on-error"]).toBeUndefined();
  });

  it("gives the publish job time for seven uploads and the read-back", () => {
    expect(jobs.publish["timeout-minutes"]).toBeGreaterThanOrEqual(30);
  });

  it("checks the tarball against the engine packages of the artifact it came in, before anything is published", () => {
    const { shrinkwrap, publish } = jobs;
    const download = shrinkwrap.steps.find((step) => String(step.uses ?? "").startsWith("actions/download-artifact@"));
    const check = shrinkwrap.steps[runs(shrinkwrap.steps, "shrinkwrap-pack.mjs check")];
    expect(download.with).toEqual({ name: "rerail-package", path: "release" });
    expect(check.env.RERAIL_ENGINE_PACKAGES).toBe("release");
    expect(publish.needs).toContain("shrinkwrap");
  });

  it("reads back the dist-tag of core and of each engine and GPU kernels package published with it", () => {
    const { publish } = jobs;
    expect(publish.outputs.kernels).toBe("${{ steps.kernels-specs.outputs.specs }}");
    const specs = publish.steps.find((step) => step.id === "kernels-specs");
    expect(specs.run).toContain('node scripts/release/kernels/packages.mjs specs release "$RELEASE_CHANNEL"');
    expect(specs.env).toEqual({ RELEASE_CHANNEL: "${{ needs.metadata.outputs.channel }}" });
    const check = jobs["dist-tags"].steps[runs(jobs["dist-tags"].steps, "dist-tags-check.mjs")];
    expect(check.run).toContain('node scripts/release/engine/release.mjs specs "$VERSION" "$CHANNEL"');
    expect(check.run).toContain('RELEASED="@neralabs/rerail@${VERSION}:${CHANNEL} ${engines} ${KERNELS}" node scripts/release/dist-tags-check.mjs');
    expect(check.env).toEqual({ VERSION: "${{ needs.metadata.outputs.version }}", CHANNEL: "${{ needs.metadata.outputs.channel }}", KERNELS: "${{ needs.publish.outputs.kernels }}" });
  });

  it("moves latest for core and then each engine package of the version, raises next for all of them and reads all of them back", () => {
    const steps = jobs.promote.steps;
    const list = steps.findIndex((step) => step.id === "packages");
    const move = runs(steps, "npm dist-tag add");
    const raise = runs(steps, "raise-next.mjs");
    const check = runs(steps, "dist-tags-check.mjs");
    const specs = "${{ steps.packages.outputs.specs }}";
    // Core first, then whatever engine packages the version has: none for one from before them, so a put-back to it
    // moves core alone.
    expect(steps[list].run).toContain('engines="$(node scripts/release/engine/release.mjs specs "$VERSION")"');
    expect(steps[list].run).toContain('echo "specs=@neralabs/rerail@${VERSION} ${engines}" >> "$GITHUB_OUTPUT"');
    expect(list).toBeGreaterThan(runs(steps, "superseded"));
    expect([move, raise, check]).toEqual([list + 1, list + 2, list + 3]);
    expect(steps[move].env.SPECS).toBe(specs);
    expect(steps[move].run).toContain('for spec in "${specs[@]}"; do');
    expect(steps[move].run).toContain('npm dist-tag add "$spec" latest');
    expect(steps[raise].env.SPECS).toBe(specs);
    expect(steps[raise].run).toContain('node scripts/release/raise-next.mjs "${specs[@]}"');
    expect(steps[check].env.RELEASED).toBe(specs);
  });

  it("raises next only when latest moves, never on a publish", () => {
    expect(runs(jobs.publish.steps, "raise-next.mjs")).toBe(-1);
    expect(runs(jobs.promote.steps, "raise-next.mjs")).toBeGreaterThan(-1);
  });

  it("ends a release run with the promotion of what it published, waiting for a person to approve it", () => {
    const { promote, metadata } = jobs;
    expect(promote.environment).toBe("release");
    expect(promote.needs).toEqual(["metadata", "publish", "journeys"]);
    expect(metadata.outputs.promotable).toBe("${{ steps.release-channel.outputs.promotable }}");
    expect(promote.if).toContain("needs.metadata.outputs.promotable == 'true' && needs.publish.result == 'success' && needs.journeys.result == 'success'");
    expect(promote.if).toContain("github.event_name == 'workflow_dispatch' && inputs.latest");
  });

  it("runs the release journeys on the published version once next names it, outside the release environment", () => {
    const { journeys } = jobs;
    expect(journeys.uses).toBe("./.github/workflows/journeys.yml");
    expect(journeys.needs).toEqual(["metadata", "publish", "dist-tags"]);
    expect(journeys.if).toBe("needs.metadata.outputs.promotable == 'true'");
    expect(journeys.with).toEqual({ core: "${{ needs.metadata.outputs.version }}" });
    // The provider keys by name: the agent jobs run coding agents, which get nothing else of the release's.
    expect(journeys.secrets).toEqual({ AZURE_OPENAI_API_KEY: "${{ secrets.AZURE_OPENAI_API_KEY }}", CURSOR_API_KEY: "${{ secrets.CURSOR_API_KEY }}" });
    expect(journeys.environment).toBeUndefined();
  });

  it("refuses, once approved and before moving anything, a promotion the journeys never passed on the set npm holds, though a put-back or a re-run of a finished one needs no pass", () => {
    const { promote } = jobs;
    const steps = promote.steps;
    const install = runs(steps, "npm ci --ignore-scripts");
    const putBack = steps.findIndex((step) => step.id === "no-pass-needed");
    const check = runs(steps, "journeys-record.mjs check");
    expect(steps[check].run).toBe('node scripts/release/candidates/journeys-record.mjs check --core "$VERSION"');
    expect(steps[check].if).toBe("steps.no-pass-needed.outputs.no-pass-needed != 'true'");
    expect(steps[check].env.GH_TOKEN).toBe("${{ github.token }}");
    // Older than latest is a put-back; equal to it is a promotion that stopped part-way and is run again to finish.
    expect(steps[putBack].run).toContain("compareVersions(process.env.VERSION, latest) <= 0");
    expect(install).toBeLessThan(putBack);
    expect(putBack).toBeLessThan(check);
    // The first check the job makes, ahead of every other refusal and every move.
    for (const later of ["git/ref/tags/v${VERSION}", "superseded", "npm dist-tag add"]) expect(check).toBeLessThan(runs(steps, later));
    expect(promote.permissions).toEqual({ contents: "read", "id-token": "write", actions: "read" });
  });

  it("refuses, once approved, to move latest back past a newer release, though a put-back by hand may", () => {
    const steps = jobs.promote.steps;
    const guard = runs(steps, "superseded");
    expect(guard).toBeGreaterThan(-1);
    expect(guard).toBeLessThan(runs(steps, "npm dist-tag add"));
    expect(steps[guard].if).toBe("${{ !inputs.latest }}");
  });

  it("makes the promoted version's GitHub Release the latest in a job of its own, so the publish's Release never waits on the approval", () => {
    expect(jobs["github-release"].needs).not.toContain("promote");
    const promoted = jobs["promoted-release"];
    expect(promoted.needs).toContain("promote");
    expect(promoted.permissions.contents).toBe("write");
    expect(promoted.steps.find((step) => String(step.run ?? "").includes("github-release.mjs")).env.RELEASED).toContain(":latest");
  });

  it("keys a publish retry's run by its version's tag, so its promotion waits in the tag's group, not main's, where put-backs run", () => {
    const { concurrency } = workflow("release.yml");
    expect(concurrency.group).toBe("release-${{ inputs.publish && format('refs/tags/v{0}', inputs.publish) || github.ref }}");
    expect(concurrency["cancel-in-progress"]).toBe(false);
  });

  it("writes the promoted Release from main's changelog, so a note or lead corrected on main while the release was tested is what stable users read", () => {
    const checkout = jobs["promoted-release"].steps.find((step) => String(step.uses ?? "").startsWith("actions/checkout@"));
    expect(checkout.with.ref).toBe("main");
  });

  it("moves latest only to a released plain version", () => {
    const steps = jobs.promote.steps;
    const guard = steps.findIndex((step) => String(step.run ?? "").includes("^[0-9]+\\.[0-9]+\\.[0-9]+$") && String(step.run ?? "").includes("git/ref/tags/v${VERSION}"));
    expect(guard).toBeGreaterThan(-1);
    expect(guard).toBeLessThan(runs(steps, "npm dist-tag add"));
  });

  it("reuses only main's verified artifacts: package.yml reuses and uploads engines, trays, tools, and kernels only when its caller asks, and release.yml reads release-canary.yml's and ci.yml's main pushes alone", () => {
    const pkg = workflow("package.yml");
    const input = pkg.on.workflow_call.inputs["reuse-engines"];
    expect(input).toMatchObject({ type: "boolean", default: false });
    expect(pkg.on.workflow_call.inputs["trusted-workflow"]).toMatchObject({ type: "string", default: "" });
    // Every artifact-reuse action step in package.yml must run only when the caller asked (never `||`) and forward trusted-workflow.
    const reuseActions = new Set([
      "./.github/actions/engine-artifact",
      "./.github/actions/kernels-artifact",
      "./.github/actions/tray-artifact",
    ]);
    const steps = Object.values(pkg.jobs)
      .flatMap((job) => job.steps ?? [])
      .filter((step) => reuseActions.has(step.uses));
    const modesFor = (action) => steps.filter((step) => step.uses === action).map((step) => step.with.mode).sort();
    expect(modesFor("./.github/actions/engine-artifact")).toEqual(["find", "find", "find", "upload", "upload", "upload"]);
    expect(modesFor("./.github/actions/kernels-artifact")).toEqual(["find", "upload"]);
    expect(modesFor("./.github/actions/tray-artifact")).toEqual(["find", "find", "upload", "upload"]);
    // Exactly the input, or the input and more: `||` would run the step for a caller that did not ask.
    for (const step of steps) {
      expect(String(step.if ?? ""), step.name ?? step.id).toMatch(/^inputs\.reuse-engines(\s*&&\s|$)/u);
      expect(String(step.if ?? ""), step.name ?? step.id).not.toContain("||");
      expect(step.with?.["trusted-workflow"], step.name ?? step.id).toBe("${{ inputs.trusted-workflow }}");
    }
    const calls = Object.entries(jobs).filter(([, job]) => job.uses === "./.github/workflows/package.yml");
    expect(calls.length).toBeGreaterThan(0);
    // Literals only, never a pull request's run: release-canary.yml's runs on main (zip digest and SHA256SUMS), and
    // ci.yml's engines from its pushes to main.
    for (const [name, job] of calls) {
      expect(job.with, name).toEqual({
        "reuse-engines": true,
        "trusted-workflow": ".github/workflows/release-canary.yml",
        "reuse-ci-engines": true,
      });
    }
  });

  it("never saves a compile cache store: package.yml saves only on a main push with reuse-engines after a miss", () => {
    const pkg = workflow("package.yml");
    const nativeSteps = pkg.jobs.native.steps;
    const toolSteps = pkg.jobs["kernels-tool"].steps;
    const saves = Object.values(pkg.jobs)
      .flatMap((job) => job.steps ?? [])
      .filter((step) => step.uses === "./.github/actions/rust-compile-cache/save");
    expect(saves).toHaveLength(2);

    const nativeSave = nativeSteps.find((step) => step.uses === "./.github/actions/rust-compile-cache/save");
    const buildEngine = runs(nativeSteps, "scripts/build/release-engine.mjs");
    const buildTray = runs(nativeSteps, "scripts/build/release-tray.mjs");
    expect(nativeSteps.indexOf(nativeSave)).toBeGreaterThan(buildEngine);
    expect(nativeSteps.indexOf(nativeSave)).toBeLessThan(buildTray);
    expect(nativeSave.with).toEqual({
      artifact: "${{ steps.cc.outputs.artifact }}",
      dir: "${{ steps.cc.outputs.dir }}",
    });
    expect(nativeSave.if).toBe("inputs.reuse-engines && github.event_name == 'push' && github.ref == 'refs/heads/main' && steps.engine.outputs.hit != 'true'");
    expect(nativeSave.if).not.toContain("||");

    const toolSave = toolSteps.find((step) => step.uses === "./.github/actions/rust-compile-cache/save");
    const buildTool = runs(toolSteps, "cargo build --bin rerail-engine");
    const uploadTool = toolSteps.findIndex((step) => step.uses === "./.github/actions/engine-artifact" && step.with?.mode === "upload");
    expect(toolSteps.indexOf(toolSave)).toBeGreaterThan(buildTool);
    expect(toolSteps.indexOf(toolSave)).toBeLessThan(uploadTool);
    expect(toolSave.with).toEqual({
      artifact: "${{ steps.cc.outputs.artifact }}",
      dir: "${{ steps.cc.outputs.dir }}",
    });
    expect(toolSave.if).toBe("inputs.reuse-engines && github.event_name == 'push' && github.ref == 'refs/heads/main' && steps.tool.outputs.hit != 'true'");
    expect(toolSave.if).not.toContain("||");
  });
});

describe("release-packs.yml", () => {
  const { jobs } = workflow("release-packs.yml");

  it("validates and packs each planned pack in a job of its own, every one run to the end, against the one engine the engine job builds", () => {
    const { validate, engine } = jobs;
    // The same guard as the jobs it needs, so no fork's or Dependabot's pull request reaches the matrix.
    expect(validate.if).toBe(engine.if);
    expect(engine.if).toBe(jobs["test-data"].if);
    expect(validate.strategy).toEqual({ "fail-fast": false, matrix: { pack: "${{ fromJSON(needs.plan.outputs.packs) }}" } });
    expect(validate.needs).toEqual(["plan", "test-data", "engine"]);
    expect(validate.steps.find((step) => step.name === "Download the native engine").with).toEqual({ name: "native-engine", path: "native" });
    expect(engine.steps.find((step) => step.name === "Upload the native engine").with.name).toBe("native-engine");
    for (const [id, job] of Object.entries(jobs)) expect(JSON.stringify(job).includes("release-engine.mjs"), id).toBe(id === "engine");
    const run = validate.steps.find((step) => String(step.run ?? "").includes("packs-pack.ts"));
    expect(run.env.PACK).toBe("${{ matrix.pack }}");
    expect(validate.steps.find((step) => step.name === "Upload the pack tarball").with.name).toBe("packed-${{ matrix.pack }}");
  });

  it("publishes only once every pack's job passed, from one artifact holding exactly the packs the plan named", () => {
    const { pack, tag, publish } = jobs;
    expect(pack.needs).toEqual(["plan", "validate"]);
    // No status function: a failed or cancelled validate job skips it, and with it the tags and the publish.
    expect(pack.if).not.toMatch(/always\(\)|cancelled\(\)|failure\(\)/u);
    // A folder per pack, which collectTarballs reads by the planned ids.
    expect(pack.steps.find((step) => step.uses?.startsWith("actions/download-artifact@")).with).toEqual({ pattern: "packed-*", path: "${{ runner.temp }}/packed" });
    expect(pack.steps.find((step) => String(step.run ?? "").includes("collectTarballs(")).env.PACKS).toBe("${{ needs.plan.outputs.publish }}");
    expect(pack.steps.find((step) => step.name === "Upload the pack tarballs").with.name).toBe("rule-packs");
    for (const job of [tag, publish]) {
      expect(job.needs).toContain("pack");
      expect(job.steps.find((step) => step.uses?.startsWith("actions/download-artifact@")).with.name).toBe("rule-packs");
    }
  });

  it("pins the tarballs from the pack job, before any released core runs, to every job that reads them back", () => {
    const { pack, cores, tag, publish } = jobs;
    // Recorded once collected and before the upload, as the job's own output, which no other job can set.
    const record = pack.steps.findIndex((step) => String(step.run ?? "").includes("folderDigests("));
    expect(record).toBeGreaterThan(runs(pack.steps, "collectTarballs("));
    expect(record).toBeLessThan(pack.steps.findIndex((step) => step.name === "Upload the pack tarballs"));
    expect(pack.steps[record].id).toBe("digests");
    expect(pack.outputs.digests).toBe("${{ steps.digests.outputs.digests }}");
    // Each job that reads the artifact back checks it straight after the download, before anything uses it.
    for (const [id, job, use] of [["cores", cores, "packedPackRefusals("], ["tag", tag, "packs-tag.mjs"], ["publish", publish, "packs-publish.mjs"]]) {
      const download = job.steps.findIndex((step) => step.uses?.startsWith("actions/download-artifact@"));
      const check = runs(job.steps, "checkDigests(");
      expect(check, id).toBe(download + 1);
      expect(job.steps[check].env.PACK_DIGESTS, id).toBe("${{ needs.pack.outputs.digests }}");
      expect(runs(job.steps, use), id).toBeGreaterThan(check);
      expect(job.needs, id).toContain("pack");
    }
  });

  it("loads the tarballs with the published cores only after the pack job, in a job with no write token, before the tags", () => {
    const { cores, tag, publish } = jobs;
    // A released core's code runs nowhere else in the run, so no core runs before the pack job records the digests.
    for (const [id, job] of Object.entries(jobs)) expect(JSON.stringify(job).includes("packedPackRefusals("), id).toBe(id === "cores");
    expect(cores.needs).toEqual(["plan", "pack"]);
    expect(cores.permissions).toEqual({ contents: "read" });
    expect(cores.environment).toBeUndefined();
    expect(JSON.stringify(cores)).not.toContain("secrets.");
    expect(cores.if).toBe("needs.plan.outputs.publish != '' && (github.event_name == 'push' || github.head_ref == 'changeset-release/main')");
    expect(tag.needs).toContain("cores");
    expect(publish.needs).toContain("cores");
  });

  // packs-publish.mjs goes on past a pack whose publish fails and names in `released` only what did publish, then fails:
  // what acts after it acts on those alone, even though the publish job failed.
  it("reads back and requests the promotion of exactly the packs a publish job published, though it failed part way", () => {
    const after = Object.entries(jobs).filter(([, job]) => [job.needs ?? []].flat().includes("publish"));
    expect(after.map(([id]) => id)).toEqual(["dist-tags", "first-publish", "request-promotion"]);
    for (const id of ["dist-tags", "request-promotion"]) {
      expect(jobs[id].if, id).toMatch(/^\$\{\{ !cancelled\(\) && .*needs\.publish\.outputs\.released != '' \}\}$/u);
      expect(JSON.stringify(jobs[id].steps), id).toContain("${{ needs.publish.outputs.released }}");
    }
    // first-publish reads only the plan, and moves nothing.
    expect(JSON.stringify(jobs["first-publish"])).not.toContain("needs.publish.outputs");
  });

  it("starts, after a release run's publish, a promotion of exactly what it published", () => {
    const request = jobs["request-promotion"];
    expect(request.needs).toBe("publish");
    expect(request.permissions).toEqual({ actions: "write" });
    expect(request.steps[0].env.RELEASED).toBe("${{ needs.publish.outputs.released }}");
    expect(request.steps[0].run).toContain('gh workflow run release-packs.yml --ref main -f released="$RELEASED"');
    expect(jobs["promote-plan"].steps.find((step) => step.id === "plan").env.RELEASED).toBe("${{ inputs.released }}");
  });

  it("gives a release run's promotion a group of its own, so waiting for approval holds back no later release or put-back", () => {
    const { concurrency } = workflow("release-packs.yml");
    expect(concurrency.group).toContain("format('release-packs-promote-{0}', github.run_id)");
    expect(concurrency.group).toContain("inputs.released != ''");
  });

  it("installs nothing the promote job runs with id-token write, so no install script reaches it", () => {
    expect(jobs.promote.steps.some((step) => step.uses === "./.github/actions/node-deps")).toBe(false);
    for (const step of jobs.promote.steps.filter((one) => String(one.run ?? "").includes("npm ci"))) expect(step.run).toBe("npm ci --ignore-scripts");
  });

  it("runs the release journeys on core's latest and the packs' next before a promotion, and on nothing for a put-back", () => {
    const { journeys, promote } = jobs;
    // The plan's `journeys` output (promotionOutputs in packs.mjs) is false only when every promotion is a put-back;
    // anything else, an empty value included, runs the journeys. The check runs whatever the plan said: whether a hold
    // is a put-back is read again once approved, since `latest` can move while the approval waits.
    const promoting = "needs.promote-plan.outputs.journeys != 'false'";
    expect(jobs["promote-plan"].outputs.journeys).toBe("${{ steps.plan.outputs.journeys }}");
    expect(journeys.uses).toBe("./.github/workflows/journeys.yml");
    expect(journeys.needs).toBe("promote-plan");
    expect(journeys.if).toContain(promoting);
    expect(journeys.with).toEqual({ core: "latest" });
    // The provider keys by name: the packs' promotion has no reason to hand the journeys anything else.
    expect(journeys.secrets).toEqual({ AZURE_OPENAI_API_KEY: "${{ secrets.AZURE_OPENAI_API_KEY }}", CURSOR_API_KEY: "${{ secrets.CURSOR_API_KEY }}" });
    expect(journeys.environment).toBeUndefined();
    expect(promote.needs).toEqual(["promote-plan", "journeys"]);
    expect(promote.if).toContain("needs.journeys.result == 'success' || needs.promote-plan.outputs.journeys == 'false'");
    const check = runs(promote.steps, "journeys-record.mjs check");
    // The plan goes to the check too, which refuses a promotion to a version the passing set does not hold.
    expect(promote.steps[check].run).toBe('node scripts/release/candidates/journeys-record.mjs check --core latest --promote "$PROMOTE"');
    expect(promote.steps[check].env.PROMOTE).toBe("${{ needs.promote-plan.outputs.promote }}");
    expect(promote.steps[check].if).toBeUndefined();
    expect(promote.steps[runs(promote.steps, "npm ci --ignore-scripts")].if).toBeUndefined();
    expect(check).toBeLessThan(runs(promote.steps, "packs-promote.mjs"));
    expect(promote.permissions.actions).toBe("read");
  });

  it("makes each promoted pack's GitHub Release a full release", () => {
    expect(jobs.promote.outputs.promoted).toBe("${{ steps.promote.outputs.promoted }}");
    const releases = jobs["promoted-releases"];
    expect(releases.needs).toBe("promote");
    expect(releases.permissions.contents).toBe("write");
    const step = releases.steps.find((candidate) => String(candidate.run ?? "").includes("github-release.mjs"));
    expect(step.env.RELEASED).toBe("${{ needs.promote.outputs.promoted }}");
  });

  it("writes the promoted Releases from main's changelog as it is at approval, not as it was when the promotion was requested", () => {
    const checkout = jobs["promoted-releases"].steps.find((step) => String(step.uses ?? "").startsWith("actions/checkout@"));
    expect(checkout.with.ref).toBe("main");
  });
});

describe("journeys.yml", () => {
  const { jobs, on } = workflow("journeys.yml");
  const testJobs = ["scripted", "agent", "agent-windows", "agent-macos"];
  const claudeJobs = { "agent-windows": "windows-2025", "agent-macos": "macos-15" };

  it("is called by the release workflows and run by hand, on a core version or next, with each pack from next or, for a canary's set, canary", () => {
    for (const trigger of [on.workflow_call, on.workflow_dispatch]) {
      expect(trigger.inputs.core.default).toBe("next");
      expect(trigger.inputs.channel.default).toBe("next");
    }
    expect(Object.keys(on.workflow_dispatch.inputs).sort()).toEqual(["channel", "core", "ref"]);
    expect(on.workflow_dispatch.inputs.channel.options).toEqual([...CANDIDATE_CHANNELS]);
    expect(Object.keys(on.workflow_call.inputs).sort()).toEqual(["channel", "core", "ref"]);
    // The set the plan resolves, and the one record resolves again, take the packs from the same channel.
    const resolve = jobs.plan.steps.find((step) => step.id === "resolve");
    expect(resolve.env.CHANNEL).toBe("${{ inputs.channel }}");
    expect(resolve.run).toContain('--channel "$CHANNEL"');
    expect(on.workflow_call.outputs.core.value).toBe("${{ jobs.plan.outputs.core }}");
  });

  it("runs the scripted tier on Linux, macOS and Windows, the agent tier on Linux, and Claude Code's real session on macOS and Windows", () => {
    expect(jobs.scripted.strategy["fail-fast"]).toBe(false);
    // Each OS runs the flows and the packs' journeys in jobs of their own: together they outran Windows' 90 minutes, and
    // their kept sandboxes filled macOS's disk (#1534).
    const legs = jobs.scripted.strategy.matrix.include;
    expect(legs.map((leg) => [leg.runner, leg.part, leg.job])).toEqual([
      ["ubuntu-24.04", "flows", "scripted-linux"], ["macos-15", "flows", "scripted-macos"], ["windows-2025", "flows", "scripted-windows"],
      ["ubuntu-24.04", "packs", "packs-linux"], ["macos-15", "packs", "packs-macos"], ["windows-2025", "packs", "packs-windows"],
    ]);
    const scriptedRun = jobs.scripted.steps[runs(jobs.scripted.steps, "npm run journeys")];
    expect(scriptedRun.env.PART).toBe("${{ matrix.part }}");
    expect(scriptedRun.run).toContain('if [ "$PART" = packs ]; then files=("$packs"); else files=(--exclude \'journeys/agent/**\' --exclude "$packs"); fi');
    for (const job of testJobs) expect(jobs[job].steps[runs(jobs[job].steps, "npm run journeys")].env.RERAIL_JOURNEY_KEEP, job).toBe("artifacts");
    expect(jobs.agent["runs-on"]).toBe("ubuntu-24.04");
    const agentRun = jobs.agent.steps[runs(jobs.agent.steps, "npm run journeys")].run;
    expect(agentRun).toContain("--agent journeys/agent ");
    for (const [job, runner] of Object.entries(claudeJobs)) {
      expect(jobs[job]["runs-on"], job).toBe(runner);
      expect(jobs[job].steps[runs(jobs[job].steps, "npm run journeys")].run, job).toContain("--agent journeys/agent/real-agents.journey.ts");
    }
    // A1 reads the Claude Code plugin from the candidate's tag.
    expect(jobs.agent.steps.find((step) => String(step.uses ?? "").startsWith("actions/checkout@")).with["fetch-depth"]).toBe(0);
    // Every job tests the core version the plan resolved, from the commit it resolved, and fails when vitest wrote no
    // report, so a job that ran nothing never counts as passed.
    for (const job of testJobs) {
      const steps = jobs[job].steps;
      const run = steps[runs(steps, "npm run journeys")];
      expect(jobs[job].needs).toBe("plan");
      expect(run.env.CORE).toBe("${{ needs.plan.outputs.core }}");
      expect(run.run).toMatch(/set -e(uo|o) pipefail/u);
      expect(run.run).toContain('node scripts/release/candidates/journeys-record.mjs ran --report "$RESULTS/results.json"');
      expect(steps.find((step) => String(step.uses ?? "").startsWith("actions/checkout@")).with.ref).toBe("${{ needs.plan.outputs.commit }}");
      // The journeys resolve the set on the plan's channel (journeys/support/run-config.ts), from npm alone.
      expect(run.env.RERAIL_JOURNEY_CHANNEL).toBe("${{ inputs.channel }}");
      expect(run.run).toContain('npm run journeys -- --core "$CORE" ');
      expect(run.run).not.toContain("--build");
    }
  });

  it("uploads an agent job's transcripts only once the provider keys are blanked in them", () => {
    for (const job of ["agent", ...Object.keys(claudeJobs)]) {
      const steps = jobs[job].steps;
      const redact = steps.findIndex((step) => step.id === "redact");
      const upload = steps.findIndex((step) => String(step.uses ?? "").startsWith("actions/upload-artifact@"));
      expect(steps[redact].run).toContain("journeys-record.mjs redact");
      expect(steps[redact].if).toBe("always()");
      expect(upload).toBeGreaterThan(redact);
      expect(steps[upload].if).toBe("always() && steps.redact.outcome == 'success'");
    }
  });

  it("records a pass only when every job passed, under the complete set's hash with a separate canary-channel record, for 90 days", () => {
    const { record } = jobs;
    // journeys-record.mjs reads a canary run's pass from this job's result, by its name.
    expect(record.name).toBe(RECORD_JOB);
    expect(record.needs).toEqual(["plan", ...testJobs]);
    expect(record.if).toBe("success()");
    // A run given another ref tests other journeys than its workflow's ref, which a pass vouches for: it records nothing.
    const otherCode = runs(record.steps, '"$COMMIT" != "$GITHUB_SHA"');
    expect(record.steps[otherCode].env.COMMIT).toBe("${{ needs.plan.outputs.commit }}");
    expect(record.steps[otherCode].run).toContain("exit 1");
    const moved = runs(record.steps, "journeys-record.mjs resolve");
    expect(otherCode).toBeLessThan(moved);
    const upload = record.steps.findIndex((step) => String(step.uses ?? "").startsWith("actions/upload-artifact@"));
    expect(record.steps[moved].env.HASH).toBe("${{ needs.plan.outputs.hash }}");
    expect(moved).toBeLessThan(upload);
    expect(record.steps[upload].with).toMatchObject({ name: "journeys-pass-${{ needs.plan.outputs.hash }}", "retention-days": 90, overwrite: true, "if-no-files-found": "error" });
    expect(record.steps[moved].env.CHANNEL).toBe("${{ inputs.channel }}");
    expect(record.steps[moved].run).toContain('--channel "$CHANNEL"');
    // The gates on next find a canary's pass by the full set's hash, recorded only
    // on the canary channel: a pass with next's packs is no canary's.
    const byCore = record.steps.findIndex((step) => step.name === "Upload the canary pass record");
    expect(byCore).toBeGreaterThan(moved);
    expect(record.steps[byCore].if).toBe("inputs.channel == 'canary'");
    expect(record.steps[byCore].with).toMatchObject({ name: "journeys-pass-canary-${{ needs.plan.outputs.hash }}", path: "${{ runner.temp }}/tested/candidate-set.json", "retention-days": 90, overwrite: true, "if-no-files-found": "error" });
  });

  it("writes the run summary whatever the jobs' outcome, from every job, saying when no pass was recorded", () => {
    const { summary } = jobs;
    expect(summary.needs).toEqual(["plan", ...testJobs, "record"]);
    expect(summary.if).toBe("always()");
    // Its own install or download failing must not fail the run, whose success a pass needs; record needs none of it.
    expect(summary["continue-on-error"]).toBe(true);
    expect(jobs.record.needs).not.toContain("summary");
    const written = summary.steps.find((step) => step.name === "Write the run summary");
    expect(written.run).toContain("jobs=scripted-linux,scripted-macos,scripted-windows,packs-linux,packs-macos,packs-windows\n");
    expect(written.run).toContain('if [ "$AGENT" != skipped ]; then jobs="$jobs,agent-linux"; fi');
    expect(written.run).toContain('if [ "$AGENT_WINDOWS" != skipped ]; then jobs="$jobs,agent-windows"; fi');
    expect(written.run).toContain('if [ "$AGENT_MACOS" != skipped ]; then jobs="$jobs,agent-macos"; fi');
    expect(written.run).toContain('--jobs "$jobs"');
    expect(written.env.AGENT).toBe("${{ needs.agent.result }}");
    expect(written.env.AGENT_WINDOWS).toBe("${{ needs.agent-windows.result }}");
    expect(written.env.AGENT_MACOS).toBe("${{ needs.agent-macos.result }}");
    expect(written.run).toContain('--recorded "$RECORDED"');
    expect(written.env.RECORDED).toBe("${{ needs.record.result }}");
  });

  it("builds the journey review from every job's results after the summary, and uploads it, never failing the run", () => {
    const { summary, scripted } = jobs;
    const names = summary.steps.map((step) => step.name);
    const build = summary.steps.find((step) => step.name === "Build the journey review");
    expect(names.indexOf("Build the journey review")).toBeGreaterThan(names.indexOf("Write the run summary"));
    // build.ts runs through tsx, which the job's install brings.
    expect(names.indexOf("Install the release scripts' dependencies")).toBeGreaterThan(-1);
    expect(build.run).toContain('journeys/review/build.ts --in "$RUNNER_TEMP/results"');
    expect(build.run).toContain('--summary "$GITHUB_STEP_SUMMARY"');
    expect(build.env.JOURNEYS_COMMIT).toBe("${{ needs.plan.outputs.commit }}");
    expect(build["continue-on-error"]).toBe(true);
    expect(build.if).toBe("${{ !cancelled() }}");
    expect(summary.steps.find((step) => step.name === "Upload the journey review").if).toBe("${{ !cancelled() }}");
    expect(summary.steps.find((step) => step.name === "Upload the journey review").with).toMatchObject({ name: "journeys-review", path: "${{ runner.temp }}/journeys-review/" });
    // The scripted journeys, and the agent tier's skills journey, which runs in the Linux agent job alone; that job blanks
    // the provider keys in its folder, the review data with it, before the upload.
    for (const [job, name] of [[scripted, "Run the scripted journeys"], [jobs.agent, "Run the agent journeys"]]) {
      const run = job.steps.find((step) => step.name === name);
      expect(run.env.RERAIL_JOURNEY_REVIEW_DIR, name).toBe("${{ runner.temp }}/journeys/review");
      const upload = job.steps.find((step) => String(step.uses ?? "").startsWith("actions/upload-artifact@"));
      expect(upload.with.path, name).toContain("${{ runner.temp }}/journeys/review/");
    }
    const agentSteps = jobs.agent.steps.map((step) => step.name);
    expect(agentSteps.indexOf("Blank the provider keys in the kept artifacts")).toBeGreaterThan(-1);
    expect(agentSteps.indexOf("Blank the provider keys in the kept artifacts")).toBeLessThan(agentSteps.indexOf("Upload the results and the kept sandboxes' artifacts"));
  });

  // `ref` can name any commit GitHub serves for this repository, a fork's pull request head among them, and the agent
  // jobs hold the provider keys.
  it("runs the agent tier, which holds the provider keys, only on the run's own commit", () => {
    for (const job of ["agent", ...Object.keys(claudeJobs)]) expect(jobs[job].if, job).toBe("needs.plan.outputs.commit == github.sha");
    expect(jobs.scripted.if).toBeUndefined();
  });

  it("runs no job in the release environment, and hands the provider keys only to the steps that run the agents or blank them", () => {
    for (const [id, job] of Object.entries(jobs)) {
      expect(job.environment, id).toBeUndefined();
      expect(JSON.stringify(job.env ?? {}), id).not.toContain("secrets.");
      for (const step of job.steps ?? []) {
        const secrets = [...JSON.stringify(step).matchAll(/secrets\.([A-Z_]+)/gu)].map((match) => match[1]);
        if (secrets.length === 0) continue;
        expect(["agent", ...Object.keys(claudeJobs)], `${id}: ${step.name}`).toContain(id);
        expect(String(step.run ?? ""), `${id}: ${step.name}`).toMatch(/npm run journeys|journeys-record\.mjs redact/u);
        for (const secret of secrets) expect(["AZURE_OPENAI_API_KEY", "CURSOR_API_KEY"]).toContain(secret);
      }
    }
  });
});

describe("release-canary.yml", () => {
  const wf = workflow("release-canary.yml");
  const { jobs, on, concurrency, permissions } = wf;

  it("triggers nightly and on workflow_dispatch, never on a push, with read-only default permissions", () => {
    expect(wf.name).toBe("Release canary");
    expect(Object.keys(on).sort()).toEqual(["schedule", "workflow_dispatch"]);
    expect(on.schedule).toHaveLength(1);
    expect(on.schedule[0].cron).toMatch(/^\d+ \d+ \* \* \*$/u);
    expect(permissions).toEqual({ contents: "read" });
  });

  // A run-wide group would either cancel a run mid-publish or keep a newer run waiting behind an older one's build, and
  // groups per job would let two runs plan the same canary number: the gate holds every plan behind every older run.
  it("gates every run behind its older runs before the plan, in a job that holds actions: write and installs nothing", () => {
    expect(concurrency).toBeUndefined();
    for (const [id, job] of Object.entries(jobs)) expect(job.concurrency, id).toBeUndefined();
    const { supersede, plan } = jobs;
    expect(supersede.if).toBe(plan.if);
    expect(plan.needs).toBe("supersede");
    expect(supersede.name).toBe(GATE_JOB);
    expect(supersede.permissions).toEqual({ contents: "read", actions: "write" });
    expect(supersede.steps.find((step) => String(step.uses ?? "").startsWith("actions/checkout@")).with["persist-credentials"]).toBe(false);
    expect(supersede.steps.filter((step) => step.run !== undefined).map((step) => step.run)).toEqual(["node scripts/release/candidates/canary-supersede.mjs gate"]);
    // The gate never cancels a run that has started a job publishing to npm: those are the jobs holding id-token: write.
    const publishing = Object.values(jobs).filter((job) => job.permissions?.["id-token"] === "write").map((job) => job.name);
    expect(publishing.sort()).toEqual([...PUBLISHING_JOBS].sort());
  });

  it("plans only on neralabs main with full history, passes GitHub context through env, and restricts reuse to release-canary.yml", () => {
    const { plan, package: pkg } = jobs;
    expect(plan.if).toBe("github.repository == 'neralabs/rerail' && github.ref == 'refs/heads/main'");
    const checkout = plan.steps.find((step) => String(step.uses ?? "").startsWith("actions/checkout@"));
    expect(checkout.with["fetch-depth"]).toBe(0);
    const planStep = plan.steps.find((step) => step.id === "plan");
    expect(planStep.env).toEqual({
      EVENT: "${{ github.event_name }}",
      AFTER: "${{ github.sha }}",
    });
    expect(planStep.run).toContain("node scripts/release/candidates/canary-build.mjs plan");
    expect(planStep.run).not.toContain("${{");
    expect(pkg.uses).toBe("./.github/workflows/package.yml");
    expect(pkg.needs).toBe("plan");
    expect(pkg.if).toBe("needs.plan.outputs.publish == 'true'");
    expect(pkg.with).toEqual({
      version: "${{ needs.plan.outputs.version }}",
      "reuse-engines": true,
      "trusted-workflow": ".github/workflows/release-canary.yml",
      "reuse-ci-engines": true,
    });
  });

  it("stamps the planned canary version before checking the packed shrinkwrap against the artifact", () => {
    const { shrinkwrap, publish } = jobs;
    const steps = shrinkwrap.steps;
    const stamp = runs(steps, "main-build.mjs stamp");
    const download = steps.findIndex((step) => String(step.uses ?? "").startsWith("actions/download-artifact@"));
    const check = runs(steps, "shrinkwrap-pack.mjs check");
    expect(stamp).toBeGreaterThan(runs(steps, "npm ci --ignore-scripts"));
    expect(steps[stamp].env.VERSION).toBe("${{ needs.plan.outputs.version }}");
    expect(steps[download].with).toEqual({ name: "rerail-package", path: "release" });
    expect(check).toBeGreaterThan(stamp);
    expect(check).toBeGreaterThan(download);
    expect(steps[check].env.RERAIL_ENGINE_PACKAGES).toBe("release");
    expect(publish.needs).toContain("shrinkwrap");
  });

  it("publishes in the publish-only release-canary environment: re-checks publishRefusal for canary, orders engines -> kernels -> core, and never touches next or latest", () => {
    const { publish } = jobs;
    const steps = publish.steps;
    expect(publish.environment).toBe("release-canary");
    expect(publish.permissions).toEqual({ contents: "read", "id-token": "write" });
    expect(publish["timeout-minutes"]).toBeGreaterThanOrEqual(30);
    // No node_modules installed in the id-token: write job.
    expect(runs(steps, "npm ci")).toBe(-1);
    const guard = runs(steps, "publishRefusal(");
    const engines = runs(steps, "engine/release.mjs publish");
    const kernels = runs(steps, "kernels/packages.mjs publish");
    const core = runs(steps, "npm publish");
    expect(guard).toBeGreaterThan(-1);
    expect(steps[guard].run).toContain("CANARY_TAG");
    expect(steps[guard].run).not.toMatch(/nextInFlightRefusal|nextPublishRefusal/u);
    expect(engines).toBeGreaterThan(guard);
    expect(kernels).toBeGreaterThan(engines);
    expect(core).toBeGreaterThan(kernels);
    expect(steps[engines].env).toEqual({ RELEASE_CHANNEL: "canary", RELEASE_VERSION: "${{ needs.plan.outputs.version }}" });
    expect(steps[kernels].env).toEqual({ RELEASE_CHANNEL: "canary", RELEASE_VERSION: "${{ needs.plan.outputs.version }}" });
    expect(steps[core].env.PACKAGE_TARBALL).toBe("release/${{ needs.package.outputs.tarball }}");
    expect(steps[core].env.RELEASE_CHANNEL).toBe("canary");
    expect(steps[core].run).toContain("--tag canary --provenance");
    // "Already on npm" passes only for this run's own build: another run can publish the number this one planned first.
    expect(steps[core].env.RELEASE_COMMIT).toBe("${{ github.sha }}");
    expect(steps[core].run.indexOf("publishedFromOtherCommit(")).toBeGreaterThan(steps[core].run.indexOf("alreadyOnRegistry("));
    expect(steps[core].run.indexOf("publishedFromOtherCommit(")).toBeLessThan(steps[core].run.indexOf("is already on npm (a re-run)"));
    for (const step of steps.slice(engines)) {
      expect(step.if, step.name).toBeUndefined();
      expect(step["continue-on-error"], step.name).toBeUndefined();
    }
    const text = readFileSync(join(WORKFLOWS, "release-canary.yml"), "utf8");
    const code = text.split("\n").filter((line) => !/^\s*#/u.test(line)).join("\n");
    expect(code).not.toMatch(/npm dist-tag|raise-next\.mjs|github-release\.mjs|secrets: inherit|actions\/cache/u);
  });

  it("verifies published dist-tags for core, all six engine packages, and all GPU kernels packages under canary", () => {
    const { publish, "dist-tags": distTags } = jobs;
    expect(publish.outputs.kernels).toBe("${{ steps.kernels-specs.outputs.specs }}");
    const specsStep = publish.steps.find((step) => step.id === "kernels-specs");
    expect(specsStep.run).toContain("node scripts/release/kernels/packages.mjs specs release canary");
    expect(distTags.needs).toEqual(["plan", "publish"]);
    const check = distTags.steps[runs(distTags.steps, "dist-tags-check.mjs")];
    expect(check.env).toEqual({
      VERSION: "${{ needs.plan.outputs.version }}",
      KERNELS: "${{ needs.publish.outputs.kernels }}",
    });
    expect(check.run).toContain('node scripts/release/engine/release.mjs specs "$VERSION" canary');
    expect(check.run).toContain('RELEASED="@neralabs/rerail@${VERSION}:canary ${engines} ${KERNELS}" node scripts/release/dist-tags-check.mjs');
  });

  describe("rule packs", () => {
    const code = readFileSync(join(WORKFLOWS, "release-canary.yml"), "utf8").split("\n").filter((line) => !/^\s*#/u.test(line)).join("\n");

    it("plans the packs in a job of their own beside core's plan, whatever it decided, handing it the core it publishes", () => {
      const packPlan = jobs["pack-plan"];
      expect(packPlan.needs).toBe("plan");
      expect(packPlan.if).toBeUndefined();
      const step = packPlan.steps.find((one) => one.id === "packs");
      expect(step.if).toBeUndefined();
      expect(step.env).toEqual({ EVENT: "${{ github.event_name }}", AFTER: "${{ github.sha }}", CORE_PUBLISH: "${{ needs.plan.outputs.publish }}", CORE_VERSION: "${{ needs.plan.outputs.version }}" });
      // A build's number counts its version's builds on npm (nextCanaryNumber), never the workflow's run number.
      expect(code).not.toContain("run_number");
      expect(step.run).toContain("node scripts/release/candidates/canary-packs.mjs plan");
      expect(step.run).not.toContain("${{");
      expect(packPlan.outputs).toEqual({
        packs: "${{ steps.packs.outputs.packs }}",
        stamps: "${{ steps.packs.outputs.stamps }}",
        core: "${{ steps.packs.outputs.core }}",
        refused: "${{ steps.packs.outputs.refused }}",
      });
    });

    // An npm, git or changesets error in the pack plan, or any later pack job, fails only the pack path.
    it("never makes core's canary, its read-back or its notice wait on a pack job", () => {
      const packJobs = new Set(["pack-plan", "refused-packs", "pack-canaries", "pack-cores", "pack-publish", "pack-dist-tags", "prove"]);
      const needs = (id) => [jobs[id].needs ?? []].flat();
      // Every job core's publish and read-back reach through needs.
      const reached = new Set();
      const reach = (id) => {
        for (const need of needs(id)) if (!reached.has(need)) (reached.add(need), reach(need));
      };
      for (const id of ["package", "shrinkwrap", "publish", "dist-tags"]) (reached.add(id), reach(id));
      expect([...reached].filter((id) => packJobs.has(id))).toEqual([]);
      expect(Object.keys(jobs.plan.outputs)).toEqual(["publish", "version", "reason"]);
      expect(jobs.plan.steps.some((step) => String(step.run ?? "").includes("canary-packs.mjs"))).toBe(false);
      // The journeys, and so the notice, for a published core wait on the packs' jobs to finish, never on their passing.
      expect(jobs.journeys.if).toContain("!cancelled() && needs.plan.result == 'success'");
      expect(jobs.journeys.if).not.toMatch(/needs\.(prove|pack-[a-z-]+)\.result/u);
      const notify = jobs["notify-downstream"];
      expect(notify.if).toBe("${{ !cancelled() && (needs.dist-tags.result == 'success' || needs.prove.result == 'success') && needs.journeys.result == 'success' && needs.dispatch-set.result == 'success' }}");
    });

    it("runs the pack jobs only when the plan names packs, and fails the run for a pack it refused", () => {
      expect(jobs["pack-canaries"].needs).toBe("pack-plan");
      expect(jobs["pack-canaries"].if).toBe("needs.pack-plan.outputs.packs != ''");
      expect(jobs["pack-cores"].needs).toContain("pack-canaries");
      expect(jobs["pack-cores"].if).toContain("needs.pack-canaries.result == 'success'");
      expect(jobs["pack-publish"].if).toBe("${{ !cancelled() && needs.pack-cores.result == 'success' }}");
      expect(jobs["refused-packs"].needs).toBe("pack-plan");
      expect(jobs["refused-packs"].if).toBe("needs.pack-plan.outputs.refused != ''");
      expect(jobs["refused-packs"].steps.at(-1).run).toContain("exit 1");
    });

    // A publish job that failed part way still names what it published, which is read back and proved.
    it("reads back and proves every pack the publish job published, though that job failed", () => {
      const packDistTags = jobs["pack-dist-tags"];
      expect(packDistTags.needs).toBe("pack-publish");
      expect(packDistTags.if).toBe("${{ !cancelled() && needs.pack-publish.outputs.released != '' }}");
      const check = packDistTags.steps[runs(packDistTags.steps, "dist-tags-check.mjs")];
      expect(check.env).toEqual({ RELEASED: "${{ needs.pack-publish.outputs.released }}" });
      expect(check.run).toBe("node scripts/release/dist-tags-check.mjs");
      expect(jobs.prove.needs).toEqual(["pack-plan", "pack-publish", "pack-dist-tags"]);
      expect(jobs.prove.if).toBe("${{ !cancelled() && needs.pack-dist-tags.result == 'success' }}");
    });

    it("packs without the gate at the planned versions and this commit, beside the core they ship with, leaving the checkout clean, and pins the tarballs to every job that reads them", () => {
      const steps = jobs["pack-canaries"].steps;
      const packStep = steps[runs(steps, "packs-pack.ts")];
      expect(packStep.run).toContain('packs-pack.ts --out "$RUNNER_TEMP/rule-packs" --no-gate --git-head "$COMMIT" --core "$CORE" "${stamps[@]}" "${packs[@]}"');
      expect(packStep.run).toContain("git diff --exit-code -- packs/");
      expect(packStep.env).toEqual({ PACKS: "${{ needs.pack-plan.outputs.packs }}", STAMPS: "${{ needs.pack-plan.outputs.stamps }}", COMMIT: "${{ github.sha }}", CORE: "${{ needs.pack-plan.outputs.core }}" });
      expect(jobs["pack-canaries"].permissions).toEqual({ contents: "read" });
      for (const job of ["pack-cores", "pack-publish"]) {
        const check = jobs[job].steps[runs(jobs[job].steps, "checkDigests(")];
        expect(check.env.PACK_DIGESTS, job).toBe("${{ needs.pack-canaries.outputs.digests }}");
        expect(runs(jobs[job].steps, "checkDigests("), job).toBeLessThan(jobs[job].steps.length - 1);
      }
    });

    it("loads each pack with the core it ships beside, after core's publish, in a job with no write token, before any pack is published", () => {
      const cores = jobs["pack-cores"];
      expect(cores.needs).toEqual(["plan", "publish", "pack-plan", "pack-canaries"]);
      expect(cores.if).toContain("(needs.plan.outputs.publish != 'true' || needs.publish.result == 'success')");
      expect(cores.permissions).toEqual({ contents: "read" });
      expect(cores.environment).toBeUndefined();
      expect(cores.steps.at(-1).run).toBe('node scripts/release/candidates/canary-packs.mjs check "$RUNNER_TEMP/rule-packs" --core "$CORE"');
      expect(cores.steps.at(-1).env.CORE).toBe("${{ needs.pack-plan.outputs.core }}");
      expect(jobs["pack-publish"].needs).toEqual(["plan", "publish", "pack-canaries", "pack-cores"]);
    });

    it("publishes the packs under canary only in the publish-only release-canary environment, installing nothing beside id-token write", () => {
      const publishPacks = jobs["pack-publish"];
      expect(publishPacks.environment).toBe("release-canary");
      expect(publishPacks.permissions).toEqual({ contents: "read", "id-token": "write" });
      expect(runs(publishPacks.steps, "npm ci")).toBe(-1);
      expect(publishPacks.steps.some((step) => String(step.uses ?? "").includes("node-deps"))).toBe(false);
      const step = publishPacks.steps.at(-1);
      expect(step.run).toBe('node scripts/release/packs-publish.mjs "$RUNNER_TEMP/rule-packs"');
      expect(step.env).toEqual({ RELEASE_CHANNEL: "canary" });
      expect(publishPacks.outputs.released).toBe("${{ steps.publish.outputs.released }}");
      // Only the publish jobs hold id-token: write, and only they run in release-canary besides the notification.
      for (const [id, job] of Object.entries(jobs)) {
        if (job.permissions?.["id-token"] === "write") expect(["publish", "pack-publish"], id).toContain(id);
        if (job.environment !== undefined) expect(["publish", "pack-publish", "notify-downstream"], id).toContain(id);
      }
    });

    it("never tags a pack, writes its GitHub Release, moves a dist-tag or starts a promotion", () => {
      expect(code).not.toMatch(/packs-tag\.mjs|packs-promote|createReleaseTag|git tag|git push|gh release|gh workflow run|npm dist-tag|NEXT_TAG|--tag next/u);
    });

    it("proves the pair from npm after the packs' dist-tag check", () => {
      const { prove } = jobs;
      expect(prove.permissions).toEqual({ contents: "read" });
      const install = prove.steps[runs(prove.steps, "npm install --prefix")];
      // Core and the packs in one install, as a project depending on both has them, failing at once when npm refuses the pair.
      expect(install.run.match(/npm install/gu)).toHaveLength(1);
      expect(install.run).toContain('npm install --prefix "$RUNNER_TEMP/canary-pair" --no-audit --no-fund --no-package-lock "@neralabs/rerail@${CORE}" "${packs[@]}"');
      expect(install.run).not.toMatch(/--force|--legacy-peer-deps/u);
      expect(install.run).toMatch(/grep -q ERESOLVE "\$errors"; then[\s\S]*?exit 1/u);
      expect(install.run).toContain('import { NPM_SERVE_WAIT_MS } from "./scripts/release/dist-tags.mjs"');
      expect(install.run).toMatch(/deadline=\$\(\(SECONDS \+ wait_seconds\)\)[\s\S]*if \[ \$\(\(SECONDS \+ 30\)\) -gt "\$deadline" \]; then[\s\S]*?exit 1[\s\S]*sleep 30/u);
      // The wait is read from the checkout, so it comes first.
      const checkout = prove.steps.findIndex((step) => String(step.uses ?? "").startsWith("actions/checkout@"));
      expect(checkout).toBeGreaterThan(-1);
      expect(runs(prove.steps, "npm install --prefix")).toBeGreaterThan(checkout);
      expect(install.env.CORE).toBe("${{ needs.pack-plan.outputs.core }}");
      expect(runs(prove.steps, "canary-proof.mjs")).toBeGreaterThan(runs(prove.steps, "npm install --prefix"));
    });
  });

  it("notifies downstream consumers after dist-tags using CANARY_DISPATCH_TARGETS, derived repo list, and a downscoped actions:write app token, and parses (and so warns of no targets) on every publish", () => {
    const notify = jobs["notify-downstream"];
    expect(notify.needs).toEqual(["plan", "pack-plan", "dist-tags", "prove", "journeys", "dispatch-set"]);
    expect(notify.if).toContain("needs.dist-tags.result == 'success'");
    expect(notify.if).toContain("needs.journeys.result == 'success'");
    expect(notify.environment).toBe("release-canary");
    expect(notify.permissions).toEqual({ contents: "read" });

    const checkoutStep = notify.steps.find((step) => String(step.uses ?? "").startsWith("actions/checkout@"));
    expect(checkoutStep.uses).toMatch(/^actions\/checkout@[0-9a-f]{40}$/u);
    expect(checkoutStep.if).toBeUndefined();
    expect(checkoutStep.with).toEqual({ "fetch-depth": 1, "persist-credentials": false });

    const nodeStep = notify.steps.find((step) => String(step.uses ?? "").startsWith("actions/setup-node@"));
    expect(nodeStep.uses).toMatch(/^actions\/setup-node@[0-9a-f]{40}$/u);
    expect(nodeStep.if).toBeUndefined();
    expect(nodeStep.with).toEqual({ "node-version": "24" });

    const parseStep = notify.steps.find((step) => step.id === "parse");
    expect(parseStep.if).toBeUndefined();
    expect(parseStep.env).toEqual({
      CANARY_DISPATCH_TARGETS: "${{ vars.CANARY_DISPATCH_TARGETS }}",
    });
    expect(parseStep.run).toBe("node scripts/release/candidates/canary-dispatch.mjs parse");

    const tokenStep = notify.steps.find((step) => step.id === "dispatch-token");
    expect(tokenStep.uses).toMatch(/^actions\/create-github-app-token@[0-9a-f]{40}$/u);
    expect(tokenStep.if).toBe("steps.parse.outputs.count != '0'");
    expect(tokenStep.with).toEqual({
      "client-id": "${{ vars.RELEASE_APP_CLIENT_ID }}",
      "private-key": "${{ secrets.RELEASE_APP_PRIVATE_KEY }}",
      owner: "${{ github.repository_owner }}",
      repositories: "${{ steps.parse.outputs.repos }}",
      "permission-actions": "write",
    });
    const permissionKeys = Object.keys(tokenStep.with).filter((key) => key.startsWith("permission-"));
    expect(permissionKeys).toEqual(["permission-actions"]);

    const dispatchStep = notify.steps.find((step) => String(step.run ?? "").includes("canary-dispatch.mjs dispatch"));
    expect(dispatchStep.if).toBe("steps.parse.outputs.count != '0'");
    expect(dispatchStep.env).toEqual({
      GH_TOKEN: "${{ steps.dispatch-token.outputs.token }}",
      GITHUB_REPOSITORY_OWNER: "${{ github.repository_owner }}",
      CANARY_DISPATCH_TARGETS: "${{ vars.CANARY_DISPATCH_TARGETS }}",
      VERSION: "${{ needs.journeys.outputs.core }}",
      CANARY: "${{ steps.canary.outputs.version }}",
    });
    expect(dispatchStep.run).toBe("node scripts/release/candidates/canary-dispatch.mjs dispatch");
    // npm's canary now, read before the dispatch, failing the job when npm cannot be read: a re-run of an older run
    // sends nothing once a newer canary is out.
    const canaryStep = notify.steps.find((step) => step.id === "canary");
    expect(notify.steps.indexOf(canaryStep)).toBeLessThan(notify.steps.indexOf(dispatchStep));
    expect(canaryStep.if).toBe("steps.parse.outputs.count != '0'");
    expect(canaryStep.run).toContain("set -euo pipefail");
    expect(canaryStep.run).toContain('canary="$(npm view @neralabs/rerail dist-tags.canary --registry https://registry.npmjs.org)"');

    for (const step of notify.steps) {
      if (step.run !== undefined) expect(String(step.run), step.name ?? step.id).not.toContain("${{");
    }

    const text = readFileSync(join(WORKFLOWS, "release-canary.yml"), "utf8");
    expect(text).not.toMatch(/CANARY_DISPATCH_REPO|CANARY_DISPATCH_WORKFLOWS/u);
  });

  // A job that waits for npm to serve a version this run or an earlier one just published waits as long as the release's
  // read-backs (NPM_SERVE_WAIT_MS); one that ends first fails with nothing said.
  it("gives every job that waits for npm to serve a pack canary or its core that wait and 10 minutes more", () => {
    const waiting = [];
    for (const [id, job] of Object.entries(jobs)) {
      const steps = job.steps ?? [];
      if (runs(steps, "canary-packs.mjs check") === -1 && runs(steps, "NPM_SERVE_WAIT_MS") === -1) continue;
      waiting.push(id);
      expect(job["timeout-minutes"], id).toBeGreaterThanOrEqual(NPM_SERVE_WAIT_MS / 60_000 + 10);
    }
    expect(waiting).toEqual(["pack-cores", "prove"]);
  });

  // Core's published version after read-back, else pack-plan's newest shipped core, including quiet nights.
  it("tests the core the run published, else pack-plan's shipped core, quiet nights included", () => {
    const { journeys } = jobs;
    expect(journeys.uses).toBe("./.github/workflows/journeys.yml");
    expect(journeys.needs).toEqual(["plan", "pack-plan", "dist-tags", "prove"]);
    expect(journeys.with).toEqual({
      core: "${{ needs.dist-tags.result == 'success' && needs.plan.outputs.version || needs.pack-plan.outputs.core || 'canary' }}",
      channel: "canary",
    });
    // A failed core publish runs no journeys; a quiet night uses pack-plan's newest shipped core.
    expect(journeys.if).toContain("(needs.plan.outputs.publish != 'true' || needs.dist-tags.result == 'success')");
    expect(journeys.permissions).toEqual({ contents: "read", actions: "read" });
    expect(journeys.secrets).toEqual({ AZURE_OPENAI_API_KEY: "${{ secrets.AZURE_OPENAI_API_KEY }}", CURSOR_API_KEY: "${{ secrets.CURSOR_API_KEY }}" });
    expect(journeys.environment).toBeUndefined();
    // canary-dispatch.mjs sends $VERSION as each workflow's rerail_version input: the core the journeys tested.
    const notify = jobs["notify-downstream"];
    const dispatchStep = notify.steps.find((step) => String(step.run ?? "").includes("canary-dispatch.mjs dispatch"));
    expect(dispatchStep.env.VERSION).toBe("${{ needs.journeys.outputs.core }}");
    const check = jobs["dispatch-set"];
    const exact = check.steps.find((step) => step.name === "Require the exact canary set that passed the journeys");
    expect(check.environment).toBeUndefined();
    expect(check.outputs.attempt).toBe("${{ github.run_attempt }}");
    const attempt = jobs["notify-downstream"].steps[0];
    expect(attempt.name).toBe("Require this attempt's canary set check");
    expect(attempt.env.CHECK_ATTEMPT).toBe("${{ needs.dispatch-set.outputs.attempt }}");
    expect(attempt.run).toContain('if [ "$CHECK_ATTEMPT" != "$GITHUB_RUN_ATTEMPT" ]; then');
    expect(attempt.run).toContain("exit 1");
    expect(attempt.run).toContain("Re-run 'Check the exact canary set before dispatch'");
    expect(check.permissions).toEqual({ contents: "read", actions: "read" });
    expect(check.needs).toEqual(["plan", "pack-plan", "dist-tags", "prove", "journeys"]);
    expect(exact.run).toBe('node scripts/release/candidates/journeys-record.mjs check --core "$VERSION" --channel canary --hash "$HASH"');
    expect(exact.env.HASH).toBe("${{ needs.journeys.outputs.hash }}");
    // No npm-installed dependency can write GITHUB_ENV beside the release App key or minted dispatch token.
    expect(runs(jobs["notify-downstream"].steps, "npm ci")).toBe(-1);
    expect(runs(jobs["notify-downstream"].steps, "journeys-record.mjs")).toBe(-1);
    expect(jobs["notify-downstream"].if).toContain("needs.dispatch-set.result == 'success'");
    const packsStep = jobs["pack-plan"].steps.find((step) => step.id === "packs");
    expect(packsStep.run).toMatch(/if \[ "\$CORE_PUBLISH" = true \]; then core="\$CORE_VERSION"; fi[\s\S]*--core "\$core"/u);
  });

  // A canary the run published goes downstream only through the journeys: otherwise it stays on npm's `canary`, and the
  // run fails saying so.
  it("fails the run, saying the canary is published but sent to no one, when the journeys on a canary it published did not pass", () => {
    const withhold = jobs["withhold-downstream"];
    expect(withhold.needs).toEqual(["plan", "pack-plan", "dist-tags", "prove", "journeys"]);
    expect(withhold.if).toBe("${{ always() && (needs.dist-tags.result == 'success' || needs.prove.result == 'success') && needs.journeys.result != 'success' }}");
    expect(withhold.environment).toBeUndefined();
    const step = withhold.steps.at(-1);
    expect(step.run).toBe("node scripts/release/candidates/canary-dispatch.mjs withhold");
    expect(step.env).toEqual({
      VERSION: "${{ needs.dist-tags.result == 'success' && needs.plan.outputs.version || needs.pack-plan.outputs.core }}",
      JOURNEYS: "${{ needs.journeys.result }}",
      RUN_URL: "${{ github.server_url }}/${{ github.repository }}/actions/runs/${{ github.run_id }}",
      REVIEW_URL: "${{ needs.journeys.outputs.review-url }}",
    });
    // The two are exclusive: a published canary either passed and is dispatched, or did not and is withheld.
    expect(jobs["notify-downstream"].if).toContain("needs.journeys.result == 'success'");
  });

  // A run that has published waits, uncancelled, through its journeys; the gate of a newer run waits for all of it.
  it("gives the gate long enough for a run ahead to publish, run its journeys and notify", () => {
    expect(jobs.supersede["timeout-minutes"]).toBe(360);
    expect(PUBLISHING_JOBS).toEqual(expect.arrayContaining([jobs.publish.name, jobs["pack-publish"].name]));
  });

  it("keeps the nightly tracking issue from the nightly run's canary and journeys, letting only that job write issues", () => {
    for (const [id, job] of Object.entries(jobs)) {
      if (id === "track") continue;
      expect(job.permissions?.issues, id).toBeUndefined();
    }
    const { track } = jobs;
    // `actions: read` lists the workflow's runs and their jobs: an older night's re-run leaves the issue to a newer
    // night that reported, which the script tells by this job's name.
    expect(track.permissions).toEqual({ contents: "read", actions: "read", issues: "write" });
    expect(track.name).toBe(TRACK_JOB);
    expect(track.needs).toEqual(["plan", "dist-tags", "journeys"]);
    expect(track.if).toBe("${{ !cancelled() && github.event_name == 'schedule' && github.repository == 'neralabs/rerail' }}");
    const step = track.steps.at(-1);
    expect(step.env).toMatchObject({
      GH_TOKEN: "${{ github.token }}",
      BUILD: "${{ needs.journeys.outputs.core || needs.plan.outputs.version }}",
      PACKAGE: "${{ needs.plan.outputs.publish == 'true' && needs.dist-tags.result || needs.plan.result }}",
      JOURNEYS: "${{ needs.journeys.result }}",
    });
    expect(step.run).toContain("node scripts/release/candidates/nightly-issue.mjs track ");
    // The journey review's link and headline, from the outputs journeys.yml takes from its summary job's steps.
    expect(step.env).toMatchObject({ REVIEW_URL: "${{ needs.journeys.outputs.review-url }}", REVIEW_HEADLINE: "${{ needs.journeys.outputs.review-headline }}" });
    expect(step.run).toContain('--review-url "$REVIEW_URL" --review-headline "$REVIEW_HEADLINE"');
    const reviewed = workflow("journeys.yml");
    expect(reviewed.on.workflow_call.outputs).toMatchObject({ "review-url": { value: "${{ jobs.summary.outputs.review-url }}" }, "review-headline": { value: "${{ jobs.summary.outputs.review-headline }}" } });
    const { summary } = reviewed.jobs;
    expect(summary.outputs).toEqual({ "review-url": "${{ steps.review-upload.outputs.artifact-url }}", "review-headline": "${{ steps.review.outputs.headline }}" });
    expect(summary.steps.find((one) => one.id === "review").run).toContain('--output "$GITHUB_OUTPUT"');
    expect(summary.steps.find((one) => one.id === "review-upload").with.name).toBe("journeys-review");
    // The jobs whose results journeys.yml uploads, by the names it uploads them under.
    const tested = reviewed.jobs;
    const uploaded = (job) => tested[job].steps.find((one) => String(one.uses ?? "").startsWith("actions/upload-artifact@")).with.name.replace("journeys-results-", "");
    const results = [...tested.scripted.strategy.matrix.include.map((leg) => leg.job), uploaded("agent"), uploaded("agent-windows"), uploaded("agent-macos")];
    expect(step.run).toContain(`--jobs ${results.join(",")}\n`);
  });

  it("is a workflow whose runs record a journeys pass, as a canary of a release's core needs before next", () => {
    expect(RECORDING_WORKFLOWS).toContain(".github/workflows/release-canary.yml");
  });
});

describe("release-packs.yml beside the pack canary builds", () => {
  const { jobs } = workflow("release-packs.yml");

  it("still validates every release with the whole gate and publishes it under next", () => {
    const validate = jobs.validate.steps[runs(jobs.validate.steps, "packs-pack.ts")];
    expect(validate.run).toBe('node --import tsx scripts/release/packs-pack.ts --out "$RUNNER_TEMP/rule-packs" "$PACK"');
    const publish = jobs.publish.steps.at(-1);
    expect(publish.run).toBe('node scripts/release/packs-publish.mjs "$RUNNER_TEMP/rule-packs"');
    expect(publish.env?.RELEASE_CHANNEL).toBeUndefined();
    expect(jobs.publish.environment).toBe("release");
    const text = readFileSync(join(WORKFLOWS, "release-packs.yml"), "utf8");
    expect(text).not.toMatch(/--no-gate|--git-head|RELEASE_CHANNEL/u);
    expect(jobs.publish.needs).toContain("canary-journeys");
    const gate = jobs["canary-journeys"];
    expect(gate.needs).toEqual(["plan", "pack", "cores"]);
    expect(gate.if).toBe("github.event_name == 'push' && needs.plan.outputs.publish != ''");
    expect(gate.environment).toBeUndefined();
    expect(gate.permissions).toEqual({ contents: "read", actions: "read" });
    expect(gate.steps.find((step) => String(step.uses ?? "").startsWith("actions/checkout@")).with["fetch-depth"]).toBe(0);
    expect(gate.steps.at(-1).run).toBe('node scripts/release/candidates/journeys-record.mjs packs-canary --packs "$PACKS" --commit "$GITHUB_SHA"');
  });
});

describe("next-loads.yml", () => {
  it("runs only after Release and Release packs (checking next, not canary)", () => {
    const { on } = workflow("next-loads.yml");
    expect(on.workflow_run.workflows).toEqual(["Release", "Release packs"]);
  });
});

// release-canary.yml and release.yml take the engines ci.yml built (docs/release.md, "Automatic canary builds"): the
// native job's engine lookup names ci.yml only when its caller asks, and reads its pushes to main alone.
describe("ci.yml's engines", () => {
  const pkg = workflow("package.yml");

  it("are read only by native's engine lookup, only when release-canary.yml or release.yml asks", () => {
    expect(pkg.on.workflow_call.inputs["reuse-ci-engines"]).toMatchObject({ type: "boolean", default: false });
    const naming = Object.values(pkg.jobs)
      .flatMap((job) => job.steps ?? [])
      .filter((step) => step.with?.["ci-workflow"] !== undefined);
    expect(naming.map((step) => [step.id, step.with.mode, step.with.kind])).toEqual([["engine", "find", undefined]]);
    expect(naming[0].with["ci-workflow"]).toBe("${{ inputs.reuse-ci-engines && '.github/workflows/ci.yml' || '' }}");
    const callers = readdirSync(WORKFLOWS)
      .filter((name) => name.endsWith(".yml"))
      .flatMap((name) => Object.values(workflow(name).jobs ?? {}).filter((job) => job.uses === "./.github/workflows/package.yml").map((job) => [name, job]));
    expect(callers.length).toBeGreaterThan(1);
    // No pull request's run: the lookup passes trusted-artifact.mjs nothing past main and the workflow.
    expect(Object.keys(naming[0].with).sort()).toEqual(["ci-workflow", "mode", "target", "trusted-workflow"]);
    for (const [name, job] of callers) {
      const reusing = ["release-canary.yml", "release.yml"].includes(name);
      expect(job.with?.["reuse-ci-engines"], name).toBe(reusing ? true : undefined);
      if (reusing) expect(job.with["trusted-workflow"], name).toBe(".github/workflows/release-canary.yml");
      expect(job.permissions, name).toEqual({ contents: "read", actions: "read" });
    }
    expect(pkg.jobs.native.permissions).toEqual({ contents: "read", actions: "read" });
  });
});

// The Intel Mac engine is cross-compiled on Apple silicon, and smoked on an Intel Mac: every smoke the Apple silicon
// engine gets runs there, before its reuse uploads and before anything packs it.
describe("package.yml's Intel Mac engine", () => {
  const pkg = workflow("package.yml");
  const smokes = ["Smoke macOS Keychain device storage and native engine", "Compare native message selectors with Git"];

  it("is smoked on an Intel Mac with the Apple silicon engine's smokes, before its reuse uploads and the packing", () => {
    const legs = pkg.jobs.native.strategy.matrix.include;
    const intel = legs.find((leg) => leg.target === "x86_64-apple-darwin");
    expect(intel).toEqual({ runner: "macos-15", target: "x86_64-apple-darwin", "smoke-runner": "macos-15-intel" });
    expect(legs.filter((leg) => leg["smoke-runner"] !== undefined)).toEqual([intel]);
    const smoke = pkg.jobs["native-smoke"];
    expect(smoke["runs-on"]).toBe(intel["smoke-runner"]);
    expect(smoke.needs).toBe("native");
    expect(pkg.jobs.package.needs).toContain("native-smoke");
    const named = (steps, name) => steps.find((step) => step.name === name);
    for (const name of smokes) expect(named(smoke.steps, name).run, name).toBe(named(pkg.jobs.native.steps, name).run);
    const lastSmoke = Math.max(...smokes.map((name) => smoke.steps.findIndex((step) => step.name === name)));
    const uploads = smoke.steps.filter((step) => step.with?.mode === "upload");
    expect(uploads).toHaveLength(2);
    for (const upload of uploads) expect(smoke.steps.indexOf(upload)).toBeGreaterThan(lastSmoke);
    expect(smoke.steps.some((step) => String(step.run ?? "").includes("cargo") || String(step.run ?? "").includes("release-engine"))).toBe(false);
  });

  it("keeps its minimum macOS, checked after the build, and shares the release cache's runner", () => {
    const steps = pkg.jobs.native.steps;
    const check = runs(steps, "want_min=10.12");
    expect(check).toBeGreaterThan(runs(steps, "scripts/build/release-engine.mjs"));
    const intel = pkg.jobs.native.strategy.matrix.include.find((leg) => leg.target === "x86_64-apple-darwin");
    const cache = workflow("release-cache.yml").jobs.cargo.strategy.matrix.include.find((leg) => leg.target === "x86_64-apple-darwin");
    expect(cache.runner).toBe(intel.runner);
  });
});

describe("every release workflow", () => {
  // One table names the engine packages (ENGINE_PACKAGES in scripts/release/engine/packages.mjs), and a name is
  // permanent once published: a workflow or a host script asks the scripts for the names.
  it("spells no engine package's name", () => {
    const root = join(WORKFLOWS, "..", "..");
    const scripts = ["scripts/host/azure/guest.sh", "scripts/host/azure/guest.ps1", "scripts/host/azure/matrix.mjs", "scripts/host/windows-host.ps1", "scripts/host/windows-install-smoke.ps1"];
    const workflows = ["package.yml", "release.yml", "release-canary.yml", "env-matrix.yml", "release-pr.yml"].map((name) => `.github/workflows/${name}`);
    for (const path of [...workflows, ...scripts]) expect(readFileSync(join(root, path), "utf8").includes("@neralabs/rerail-engine-"), path).toBe(false);
  });

  // dist-tags-check.mjs reads again for up to 20 minutes while npm does not show a publish yet; a job that ends first
  // fails with no summary.
  it("gives every job that reads dist-tags back more time than dist-tags-check.mjs waits", () => {
    const checking = [];
    for (const name of ["release.yml", "release-canary.yml", "release-packs.yml"]) {
      for (const [id, job] of Object.entries(workflow(name).jobs)) {
        if (runs(job.steps ?? [], "dist-tags-check.mjs") === -1) continue;
        checking.push(`${name} ${id}`);
        expect(job["timeout-minutes"], `${name} ${id}`).toBeGreaterThanOrEqual(25);
      }
    }
    expect(checking).toEqual(["release.yml dist-tags", "release.yml promote", "release-canary.yml dist-tags", "release-canary.yml pack-dist-tags", "release-packs.yml dist-tags", "release-packs.yml promote"]);
  });

  it("reads only the outputs of the jobs each job needs, which are all GitHub gives it", () => {
    for (const name of ["release.yml", "release-canary.yml", "release-packs.yml", "journeys.yml", "release-prep.yml"]) {
      const { jobs } = workflow(name);
      for (const [id, job] of Object.entries(jobs)) {
        const needs = [job.needs ?? []].flat();
        const read = [...JSON.stringify(job).matchAll(/needs\.([a-z0-9-]+)\./gu)].map((match) => match[1]);
        for (const job_ of new Set(read)) expect(needs, `${name} ${id} reads needs.${job_}`).toContain(job_);
        // An output the needed job does not declare reads as empty, with no error. A reusable workflow's are its own.
        for (const [, job_, output] of JSON.stringify(job).matchAll(/needs\.([a-z0-9-]+)\.outputs\.([A-Za-z0-9_-]+)/gu)) {
          if (jobs[job_]?.uses === undefined) expect(Object.keys(jobs[job_]?.outputs ?? {}), `${name} ${id} reads needs.${job_}.outputs.${output}`).toContain(output);
        }
      }
    }
  });

  // dtolnay/rust-toolchain installs with `--profile minimal`: omitting any component rust-toolchain.toml lists leaves
  // the first `cargo` call to auto-install it via the rustup proxy, which intermittently fails on Ubuntu runners with
  // `detected conflict: 'bin/cargo-fmt'`.
  it("installs every component rust-toolchain.toml lists in every workflow step that uses dtolnay/rust-toolchain", () => {
    const toolchain = readFileSync(join(WORKFLOWS, "..", "..", "rust-toolchain.toml"), "utf8");
    const match = /^components\s*=\s*\[([^\]]*)\]/mu.exec(toolchain);
    const required = match === null ? [] : [...match[1].matchAll(/"([^"]+)"/gu)].map(([, name]) => name);
    expect(required.length).toBeGreaterThan(0);

    let checked = 0;
    for (const name of readdirSync(WORKFLOWS).filter((file) => file.endsWith(".yml")).sort()) {
      for (const [id, job] of Object.entries(workflow(name).jobs ?? {})) {
        for (const step of job.steps ?? []) {
          if (!String(step.uses ?? "").startsWith("dtolnay/rust-toolchain@")) continue;
          checked += 1;
          const components = String(step.with?.components ?? "").split(/[,\s]+/u).filter(Boolean);
          for (const component of required) {
            expect(components, `${name} ${id} (${step.name ?? "dtolnay/rust-toolchain"})`).toContain(component);
          }
        }
      }
    }
    expect(checked).toBeGreaterThan(0);
  });
});

describe("release-pr.yml", () => {
  const { jobs } = workflow("release-pr.yml");

  it("runs the released cores in a job that holds no write token, installing them fresh, never from a cache", () => {
    const check = jobs["core-refusals"];
    expect(check.permissions).toEqual({ contents: "read" });
    expect(JSON.stringify(check)).not.toMatch(/secrets\.|app-token|actions\/cache/u);
    expect(JSON.stringify(workflow("release-pr.yml"))).not.toContain("actions/cache");
    expect(check.outputs.refusals).toBe("${{ steps.check.outputs.refusals }}");
  });

  it("hands the Release pull request only the refusals, and versions nothing when the check did not pass", () => {
    const job = jobs["pull-request"];
    expect(job.needs).toContain("core-refusals");
    expect(job.if).toContain("needs.core-refusals.result == 'success'");
    const version = job.steps.find((step) => String(step.run ?? "").includes("release-version.mjs"));
    expect(version.env.RELEASE_CORE_REFUSALS).toBe("${{ needs.core-refusals.outputs.refusals }}");
  });
});

describe("ci.yml's Release pull request guard", () => {
  const { jobs } = workflow("ci.yml");
  const steps = jobs.lint.steps;
  const guard = steps.find((step) => step.name === "Check the Release pull request carries the release-prep commit");

  it("runs in lint after the core release notes check, only for the Release pull request from this repository, and only while RELEASE_PREP_GUARD is on", () => {
    expect(steps.indexOf(guard)).toBe(steps.findIndex((step) => step.name === "Check core's release notes") + 1);
    expect(guard.if).toBe(
      "vars.RELEASE_PREP_GUARD == 'on' && github.event_name == 'pull_request' && github.event.pull_request.head.ref == 'changeset-release/main' && github.event.pull_request.head.repo.full_name == github.repository",
    );
  });

  it("takes the head SHA through env, never interpolated into the script, and checks it at depth 3", () => {
    expect(guard.env.HEAD_SHA).toBe("${{ github.event.pull_request.head.sha }}");
    expect(guard.run).not.toContain("${{");
    expect(guard.run).toContain('git fetch --depth=3 origin "$HEAD_SHA"');
    expect(guard.run).toContain('node scripts/release/prep/guard.mjs "$HEAD_SHA"');
  });

  it("keeps ci-result needing lint, so a refusal fails the required check", () => {
    expect(jobs["ci-result"].needs).toContain("lint");
  });
});

describe("release-prep.yml", () => {
  // A caller of Reviewer's task workflow (neralabs/reviewer docs/task.md): Reviewer runs the plan and export commands,
  // the model under its tool guard, and the push job that holds the app's write token; rerail passes the task file.
  const prep = workflow("release-prep.yml");
  const text = readFileSync(join(WORKFLOWS, "release-prep.yml"), "utf8");
  const { jobs, on } = prep;
  const { prep: caller } = jobs;
  const TASK = /^neralabs\/reviewer\/\.github\/workflows\/task\.yml@([0-9a-f]{40})$/u;

  it("is one job that calls Reviewer's task workflow at a full commit sha, with reviewer_ref the same commit", () => {
    expect(Object.keys(jobs)).toEqual(["prep"]);
    const [, sha] = TASK.exec(caller.uses) ?? [];
    expect(sha).toBeDefined();
    expect(caller.with.reviewer_ref).toBe(sha);
  });

  it("passes the task file, the app, Bedrock through the release-prep role and environment, and the dispatch's inputs", () => {
    expect(caller.with).toEqual({
      reviewer_ref: caller.with.reviewer_ref,
      task_file: ".github/release-prep.md",
      app_client_id: "${{ vars.REVIEWER_APP_CLIENT_ID }}",
      provider: "bedrock",
      model: "${{ vars.RELEASE_PREP_MODEL }}",
      aws_region: "us-east-1",
      aws_role_arn: "${{ vars.RELEASE_PREP_AWS_ROLE_ARN }}",
      environment: "release-prep",
      max_turns: 800,
      max_budget_usd: "${{ (github.event.inputs.full == 'true' || github.event.inputs.entries == 'true') && '250' || '20' }}",
      // `inputs` is null on a workflow_run, and Reviewer takes only an object; the dispatch's inputs are strings here.
      inputs_json: "${{ toJSON(github.event.inputs || fromJSON('{}')) }}",
    });
  });

  it("grants only reads and the OIDC token, and names its one secret, never secrets: inherit", () => {
    expect(prep.permissions).toEqual({ contents: "read" });
    expect(caller.permissions).toEqual({ contents: "read", "pull-requests": "read", actions: "read", "id-token": "write" });
    expect(caller.secrets).toEqual({ REVIEWER_APP_PRIVATE_KEY: "${{ secrets.REVIEWER_APP_PRIVATE_KEY }}" });
    const code = text.split("\n").filter((line) => !/^\s*#/u.test(line)).join("\n");
    expect(code).not.toMatch(/secrets: inherit|BEDROCK_API_KEY/u);
  });

  it("runs after each rebuild of the Release pull request from main, and by hand, never on a Release", () => {
    expect(Object.keys(on).sort()).toEqual(["workflow_dispatch", "workflow_run"]);
    expect(on.workflow_run).toEqual({ workflows: ["Release pull request"], types: ["completed"] });
    expect(text).not.toMatch(/github\.event_name == 'release'|^ {2}release:/mu);
    expect(Object.keys(on.workflow_dispatch.inputs).sort()).toEqual(["entries", "full", "promote"]);
    expect(on.workflow_dispatch.inputs.full).toMatchObject({ type: "boolean", default: false });
    expect(on.workflow_dispatch.inputs.entries).toEqual({
      description: "Check every entry since the stable release again, as well as what merged since the last run. Run it before merging the Release pull request.",
      type: "boolean",
      default: false,
    });
    expect(on.workflow_dispatch.inputs.promote).toMatchObject({ type: "string", default: "" });
  });

  it("counts a rebuild only when release-pr.yml ran on a push to main in this repository, so a fork's pull request from a branch named main starts nothing", () => {
    expect(caller.if).toContain("github.event_name != 'workflow_run'");
    // A failure too: release-pr.yml may fail after it rebuilt the branch (in tag-core), and the plan works from the branch.
    expect(caller.if).toContain("(github.event.workflow_run.conclusion == 'success' || github.event.workflow_run.conclusion == 'failure')");
    expect(caller.if).toContain("github.event.workflow_run.head_branch == 'main'");
    expect(caller.if).toContain("github.event.workflow_run.event == 'push'");
    expect(caller.if).toContain("github.event.workflow_run.head_repository.full_name == github.repository");
    expect(caller.if).toContain("github.event.workflow_run.path == '.github/workflows/release-pr.yml'");
  });

  it("runs a dispatch only on main, so Reviewer's trusted copy is main's", () => {
    expect(caller.if).toContain("(github.event_name != 'workflow_dispatch' || github.ref == 'refs/heads/main')");
  });

  it("never runs two at once and never cancels one that started, so a push's lease is the only race", () => {
    expect(prep.concurrency["cancel-in-progress"]).toBe(false);
  });

  it("puts only a run whose job runs in the shared group, so a run that does nothing never takes the one pending place from a real run or a dispatch", () => {
    expect(prep.concurrency.group).toBe(`\${{ (${caller.if}) && 'release-prep' || format('release-prep-noop-{0}', github.run_id) }}`);
  });
});
