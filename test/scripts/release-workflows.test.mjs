// The release workflows' guards that live in their YAML, where no script can hold them: what a release tag publishes
// to, the order its seven packages are packed and published in (docs/release.md, "Engine packages"), and what may move
// `latest` (docs/release.md, "Promoting"), and where the release-prep agent's token, model and tools end
// (docs/release.md, "Release pull request").

import { existsSync, readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";
import { parse } from "yaml";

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
});

describe("release.yml", () => {
  const { jobs } = workflow("release.yml");

  it("publishes a release tag through releaseChannel, so a plain version goes to next", () => {
    const derive = jobs.metadata.steps.find((step) => step.id === "release-channel");
    expect(derive.run).toContain("releaseChannel(");
    expect(derive.run).not.toContain('?? "latest"');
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

  it("reads back the dist-tag of core and of each engine package published with it", () => {
    const check = jobs["dist-tags"].steps[runs(jobs["dist-tags"].steps, "dist-tags-check.mjs")];
    expect(check.run).toContain('node scripts/release/engine/release.mjs specs "$VERSION" "$CHANNEL"');
    expect(check.run).toContain('RELEASED="@neralabs/rerail@${VERSION}:${CHANNEL} ${engines}" node scripts/release/dist-tags-check.mjs');
    expect(check.env).toEqual({ VERSION: "${{ needs.metadata.outputs.version }}", CHANNEL: "${{ needs.metadata.outputs.channel }}" });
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
    expect(promote.needs).toEqual(["metadata", "publish"]);
    expect(metadata.outputs.promotable).toBe("${{ steps.release-channel.outputs.promotable }}");
    expect(promote.if).toContain("needs.metadata.outputs.promotable == 'true' && needs.publish.result == 'success'");
    expect(promote.if).toContain("github.event_name == 'workflow_dispatch' && inputs.latest");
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
});

describe("release-packs.yml", () => {
  const { jobs } = workflow("release-packs.yml");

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

describe("every release workflow", () => {
  // One table names the engine packages (ENGINE_PACKAGES in scripts/release/engine/packages.mjs), and a name is
  // permanent once published: a workflow or a host script asks the scripts for the names.
  it("spells no engine package's name", () => {
    const root = join(WORKFLOWS, "..", "..");
    const scripts = ["scripts/host/azure/guest.sh", "scripts/host/azure/guest.ps1", "scripts/host/azure/matrix.mjs", "scripts/host/windows-host.ps1", "scripts/host/windows-install-smoke.ps1"];
    const workflows = ["package.yml", "release.yml", "env-matrix.yml", "release-pr.yml"].map((name) => `.github/workflows/${name}`);
    for (const path of [...workflows, ...scripts]) expect(readFileSync(join(root, path), "utf8").includes("@neralabs/rerail-engine-"), path).toBe(false);
  });

  it("reads only the outputs of the jobs each job needs, which are all GitHub gives it", () => {
    for (const name of ["release.yml", "release-packs.yml", "release-prep.yml"]) {
      for (const [id, job] of Object.entries(workflow(name).jobs)) {
        const needs = [job.needs ?? []].flat();
        const read = [...JSON.stringify(job).matchAll(/needs\.([a-z0-9-]+)\./gu)].map((match) => match[1]);
        for (const job_ of new Set(read)) expect(needs, `${name} ${id} reads needs.${job_}`).toContain(job_);
      }
    }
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
  const prep = workflow("release-prep.yml");
  const { jobs, on } = prep;
  const { agent, push } = jobs;
  const step = (job, id) => job.steps.find((candidate) => candidate.id === id);
  const model = agent.steps.find((candidate) => String(candidate.uses ?? "").startsWith("anthropics/claude-code-action"));
  const uploads = (job) => job.steps.filter((candidate) => String(candidate.uses ?? "").startsWith("actions/upload-artifact@"));
  const downloads = (job) => job.steps.filter((candidate) => String(candidate.uses ?? "").startsWith("actions/download-artifact@"));
  const OUT = "${{ runner.temp }}/release-prep";
  const TRUSTED = "${{ runner.temp }}/trusted";

  it("gets the app's token with the same pinned action release-pr.yml uses", () => {
    const tokenSteps = (jobsOf) => Object.values(jobsOf).flatMap((job) => job.steps.filter((candidate) => String(candidate.uses ?? "").startsWith("actions/create-github-app-token@")).map((candidate) => candidate.uses));
    const pinned = [...new Set(tokenSteps(workflow("release-pr.yml").jobs))];
    expect(pinned).toHaveLength(1);
    expect(tokenSteps(jobs)).toEqual(pinned);
  });

  it("runs after each successful rebuild of the Release pull request from main, and by hand, never on a Release", () => {
    expect(Object.keys(on).sort()).toEqual(["workflow_dispatch", "workflow_run"]);
    expect(on.workflow_run).toEqual({ workflows: ["Release pull request"], types: ["completed"] });
    expect(readFileSync(join(WORKFLOWS, "release-prep.yml"), "utf8")).not.toMatch(/github\.event_name == 'release'|^ {2}release:/mu);
    expect(Object.keys(on.workflow_dispatch.inputs).sort()).toEqual(["entries", "full", "promote"]);
    expect(on.workflow_dispatch.inputs.full).toMatchObject({ type: "boolean", default: false });
    expect(on.workflow_dispatch.inputs.entries).toEqual({
      description: "Check every entry since the stable release again, as well as what merged since the last run. Run it before merging the Release pull request.",
      type: "boolean",
      default: false,
    });
    expect(on.workflow_dispatch.inputs.promote).toMatchObject({ type: "string", default: "" });
    expect(push.needs).toBe("agent");
  });

  it("counts a rebuild only when release-pr.yml ran on a push to main in this repository, in both jobs, so a fork's pull request from a branch named main starts nothing", () => {
    for (const job of [agent, push]) {
      expect(job.if).toContain("github.event_name != 'workflow_run'");
      // A failure too: release-pr.yml may fail after it rebuilt the branch (in tag-core), and the plan works from the branch.
      expect(job.if).toContain("(github.event.workflow_run.conclusion == 'success' || github.event.workflow_run.conclusion == 'failure')");
      expect(job.if).toContain("github.event.workflow_run.head_branch == 'main'");
      expect(job.if).toContain("github.event.workflow_run.event == 'push'");
      expect(job.if).toContain("github.event.workflow_run.head_repository.full_name == github.repository");
      expect(job.if).toContain("github.event.workflow_run.path == '.github/workflows/release-pr.yml'");
    }
  });

  it("runs a dispatch only on main, so the push job never runs push.mjs with the app's token from a branch its caller picked", () => {
    const onMain = "(github.event_name != 'workflow_dispatch' || github.ref == 'refs/heads/main')";
    expect(agent.if).toContain(onMain);
    expect(push.if).toContain(onMain);
  });

  it("never runs two at once and never cancels one that started, so a push's lease is the only race", () => {
    expect(prep.concurrency["cancel-in-progress"]).toBe(false);
  });

  it("puts only a run whose jobs run in the shared group, so a run that does nothing never takes the one pending place from a real run or a dispatch", () => {
    // The group's condition is the agent job's, which the push job adds its own to: a run they skip gets a group of its own.
    expect(prep.concurrency.group).toBe(`\${{ (${agent.if}) && 'release-prep' || format('release-prep-noop-{0}', github.run_id) }}`);
    expect(push.if).toBe(`needs.agent.outputs.kind != 'skip' && ${agent.if}`);
  });

  it("reads with the workflow's token, and only the push job holds the app's write token", () => {
    expect(prep.permissions).toEqual({ contents: "read" });
    expect(agent.permissions).toEqual({ contents: "read", "pull-requests": "read", actions: "read" });
    expect(push.permissions).toEqual({ contents: "read" });
    expect(JSON.stringify(agent)).not.toMatch(/app-token|RELEASE_APP_/u);
    expect([...JSON.stringify(agent).matchAll(/secrets\.([A-Z_]+)/gu)].map((match) => match[1])).toEqual(["RELEASE_PREP_BEDROCK_API_KEY"]);
    const token = step(push, "app-token");
    expect(token.with).toMatchObject({ "permission-contents": "write", "permission-pull-requests": "write" });
    // No install script runs while the job holds the write token.
    expect(push.steps.indexOf(token)).toBeGreaterThan(push.steps.findIndex((candidate) => candidate.uses === "./.github/actions/node-deps"));
  });

  it("checks out the rebuild's commit or main's, names that commit before the plan moves the work tree, and pushes from the same commit", () => {
    const [checkout] = agent.steps;
    expect(checkout.with).toEqual({ ref: "${{ github.event.workflow_run.head_sha || github.sha }}", "fetch-depth": 0, "persist-credentials": false });
    const source = step(agent, "source");
    expect(agent.steps.indexOf(source)).toBe(1);
    expect(source.run).toBe('echo "commit=$(git rev-parse HEAD)" >> "$GITHUB_OUTPUT"');
    expect(agent.outputs.commit).toBe("${{ steps.source.outputs.commit }}");
    const pushed = push.steps.find((candidate) => String(candidate.uses ?? "").startsWith("actions/checkout@"));
    expect(pushed.with).toEqual({ ref: "${{ needs.agent.outputs.commit }}", "fetch-depth": 0, "persist-credentials": false });
  });

  it("uses no npm cache in either job: the agent job saves none, and the push job, which holds the write token, restores none", () => {
    for (const job of [agent, push]) expect(job.steps.find((candidate) => candidate.uses === "./.github/actions/node-deps").with).toEqual({ "npm-cache": "false" });
  });

  it("starts from the previous edit set only of a successful run on main that a rebuild or a dispatch in this repository started", () => {
    const previous = step(agent, "previous");
    expect(previous.run).toContain("actions/workflows/release-prep.yml/runs?branch=main&status=success&per_page=20");
    expect(previous.run).toContain('(.event == "workflow_run" or .event == "workflow_dispatch") and .head_repository.full_name == env.GITHUB_REPOSITORY');
    expect(previous.run).toContain('select(.name == "release-prep-edits"');
    // Listed before the loop, so a failed listing fails the step instead of reading as no previous run.
    expect(previous.run).toContain('runs="$(gh api ');
  });

  it("plans with the previous run's files, which only plan.mjs reads, and hands the plan's outputs on", () => {
    const plan = step(agent, "plan");
    expect(plan.run).toBe('node scripts/release/prep/plan.mjs "$RUNNER_TEMP/release-prep"');
    expect(plan.env).toEqual({
      GH_TOKEN: "${{ github.token }}",
      GH_REPO: "${{ github.repository }}",
      RELEASE_PREP_PREVIOUS: "${{ steps.previous.outputs.edits }}",
      RELEASE_PREP_PREVIOUS_STATUS: "${{ steps.previous.outputs.status }}",
      RELEASE_PREP_FULL: "${{ inputs.full }}",
      RELEASE_PREP_ENTRIES: "${{ inputs.entries }}",
      RELEASE_PREP_PROMOTE: "${{ inputs.promote }}",
      RELEASE_PREP_STABLE_TREE: `${OUT}/stable`,
      RELEASE_PREP_TRUSTED: TRUSTED,
    });
    for (const later of agent.steps.slice(agent.steps.indexOf(plan) + 1)) expect(JSON.stringify(later.env ?? {})).not.toContain("steps.previous");
    for (const output of ["kind", "pull", "head", "release", "stable", "watermark", "reason", "entries-behind"]) expect(agent.outputs[output]).toBe(`\${{ steps.plan.outputs.${output} }}`);
  });

  it("keeps a trusted copy of this commit for the model's scripts before the plan step checks the Release commit out", () => {
    const trusted = agent.steps[runs(agent.steps, 'git worktree add --quiet --detach "$RUNNER_TEMP/trusted" HEAD')];
    expect(agent.steps.indexOf(trusted)).toBeLessThan(agent.steps.indexOf(step(agent, "plan")));
    expect(trusted.run).toContain('ln -s "$GITHUB_WORKSPACE/node_modules" "$RUNNER_TEMP/trusted/node_modules"');
  });

  it("starts the model only for an incremental run, an entries run or a full pass, never to reproduce the previous edits", () => {
    expect(model.if).toBe(["incremental", "entries", "full"].map((kind) => `steps.plan.outputs.kind == '${kind}'`).join(" || "));
    expect(agent.steps.indexOf(model)).toBeGreaterThan(agent.steps.indexOf(step(agent, "plan")));
  });

  it("runs /release-prep on its run folder on Bedrock, with a turn cap, in dontAsk mode, with no GitHub token", () => {
    expect(model.uses).toMatch(/^anthropics\/claude-code-action\/base-action@[0-9a-f]{40}$/u);
    expect(readFileSync(join(WORKFLOWS, "release-prep.yml"), "utf8")).toContain(`uses: ${model.uses} # v`);
    expect(model.with).toMatchObject({ use_bedrock: "true", prompt: `/release-prep ${OUT}` });
    // A full pass or an entries run starts some 45 agents, each spawned, its answer read, its edits applied and maybe retried.
    expect(model.with.claude_args).toContain("--max-turns ${{ (steps.plan.outputs.kind == 'full' || steps.plan.outputs.kind == 'entries') && '800' || '200' }}");
    expect(model.with.claude_args).toContain("--model ${{ vars.RELEASE_PREP_MODEL }}");
    expect(model.with.claude_args).toContain("--permission-mode dontAsk");
    // Glob and Grep exist only when --tools names them; Bash runs the three scripts alone (the allow rules and the guard).
    expect(model.with.claude_args).toContain('--tools "Read,Glob,Grep,Edit,Write,Agent,SendMessage,Bash"');
    // Working directories beside the work tree: the run's folder (the stable tree sits inside it, so its .claude/ loads
    // nothing), and the trusted copy, so a command naming its scripts is not refused as outside them.
    expect(model.with.claude_args.split("--add-dir ").slice(1).map((rest) => rest.split(" --")[0].trim())).toEqual([OUT, TRUSTED]);
    expect(model.env).toEqual({
      NODE_VERSION: "24",
      AWS_BEARER_TOKEN_BEDROCK: "${{ secrets.RELEASE_PREP_BEDROCK_API_KEY }}",
      AWS_REGION: "us-east-1",
      RELEASE_PREP_WORKSPACE: "${{ github.workspace }}",
      RELEASE_PREP_OUT: OUT,
      RELEASE_PREP_STABLE_TREE: `${OUT}/stable`,
      RELEASE_PREP_TRUSTED: TRUSTED,
    });
  });

  it("allows exactly the run's own files to write and the three trusted scripts to run, and nothing else", () => {
    const allowed = /--allowedTools "([^"]+)"/u.exec(model.with.claude_args)[1].split(",");
    expect(allowed).toEqual([
      "Read(/${{ github.workspace }}/**)",
      `Read(/${OUT}/**)`,
      ...["findings/**", "edits/**", "undo/**", "stale/**", "status.md", "baseline.md"].map((path) => `Edit(/${OUT}/${path})`),
      "Agent",
      "SendMessage",
      `Bash(node ${TRUSTED}/scripts/release/prep/apply.mjs:*)`,
      `Bash(node ${TRUSTED}/scripts/release/prep/notes-check.mjs:*)`,
      `Bash(node ${TRUSTED}/scripts/release/core-changelog-check.mjs:*)`,
    ]);
  });

  it("denies the network and reads outside the working directories, and puts every call through the guard, failing closed", () => {
    const settings = JSON.parse(model.with.settings);
    expect(settings.permissions).toEqual({
      // Named home folders, not a pattern: the work tree is under home too, and its .changelog/ must stay readable.
      deny: ["WebFetch", "WebSearch", "Read(//proc/**)", "Read(~/.claude/**)", "Read(~/.config/**)", "Read(~/.ssh/**)", "Read(~/.aws/**)"],
      blockReadsOutsideWorkingDirectories: true,
      blockWritesOutsideWorkingDirectories: true,
    });
    // A guard that times out or fails blocks the call: on PreToolUse a timed-out hook otherwise lets it through. 30
    // seconds leaves room for a cold Node.js start, so a slow runner blocks no call the guard would allow.
    const guard = { type: "command", command: `node ${TRUSTED}/scripts/release/prep/tool-guard-hook.mjs || exit 2`, timeout: 30, onFailure: "block" };
    expect(settings.hooks).toEqual({ PreToolUse: [{ matcher: "*", hooks: [guard] }] });
  });

  it("gives a local run the model step's flags and guard settings (docs/release.md, \"Run release prep locally\")", () => {
    const docs = readFileSync(join(WORKFLOWS, "..", "..", "docs", "release.md"), "utf8");
    const local = docs.slice(docs.indexOf("#### Run release prep locally"), docs.indexOf("### Before merging"));
    const flags = [...model.with.claude_args.matchAll(/(--[A-Za-z-]+)/gu)].map(([flag]) => flag);
    expect(new Set(flags)).toEqual(new Set(["--model", "--max-turns", "--permission-mode", "--tools", "--add-dir", "--allowedTools"]));
    for (const flag of [...flags, "--settings", "dontAsk", "RELEASE_PREP_WORKSPACE", "RELEASE_PREP_OUT", "RELEASE_PREP_STABLE_TREE", "RELEASE_PREP_TRUSTED"]) expect(local, flag).toContain(flag);
  });

  it("keeps the user settings source, where base-action writes the settings input with the guard", () => {
    // base-action writes `settings` to the runner's ~/.claude/settings.json (setup-claude-code-settings.ts) and loads
    // the user, project and local sources unless --setting-sources names others: `--setting-sources project` would
    // drop the guard hook and the deny rules.
    expect(model.with.claude_args).not.toContain("--setting-sources");
  });

  it("leaves the project no settings or MCP servers that would load beside the workflow's", () => {
    const root = join(WORKFLOWS, "..", "..");
    for (const path of [".claude/settings.json", ".mcp.json"]) expect(existsSync(join(root, path)), path).toBe(false);
  });

  it("exports the edit set on every run that pushes one, never when a full pass is due, from the plan's outputs, and keeps it with the status for the push job", () => {
    const exported = agent.steps[runs(agent.steps, "scripts/release/prep/export.mjs")];
    expect(exported.id).toBe("export");
    expect(agent.outputs["entries-complete"]).toBe("${{ steps.export.outputs.entries-complete }}");
    expect(agent.outputs["prs-complete"]).toBe("${{ steps.export.outputs.prs-complete }}");
    expect(exported.if).toBe(["reproduce", "incremental", "entries", "full"].map((kind) => `steps.plan.outputs.kind == '${kind}'`).join(" || "));
    expect(exported.run).toBe('node "$RUNNER_TEMP/trusted/scripts/release/prep/export.mjs" "$RUNNER_TEMP/release-prep"');
    expect(exported.env).toEqual({
      RELEASE_PREP_KIND: "${{ steps.plan.outputs.kind }}",
      RELEASE_PREP_RELEASE: "${{ steps.plan.outputs.release }}",
      RELEASE_PREP_ENTRIES_TOTAL: "${{ steps.plan.outputs.entries-total }}",
      // The plan step's list of the pull requests the run checks, never plan.json's, in the folder the model writes in.
      RELEASE_PREP_PRS: "${{ steps.plan.outputs.prs }}",
    });
    expect(agent.steps.indexOf(exported)).toBeGreaterThan(agent.steps.indexOf(model));
    const [upload] = uploads(agent);
    expect(upload.if).toBe(exported.if);
    expect(upload.with).toMatchObject({ name: "release-prep-agent", "retention-days": 7, "if-no-files-found": "error" });
    expect(upload.with.path.trim().split("\n")).toEqual([`${OUT}/edits.json`, `${OUT}/status.md`]);
  });

  it("pushes from a fresh checkout with the agent job's plan outputs, and the token only in the shell's remote", () => {
    expect(push.if).toMatch(/^needs\.agent\.outputs\.kind != 'skip' && /u);
    const [download] = downloads(push);
    expect(download.if).toBe(["reproduce", "incremental", "entries", "full"].map((kind) => `needs.agent.outputs.kind == '${kind}'`).join(" || "));
    expect(download.with).toEqual({ name: "release-prep-agent", path: "${{ runner.temp }}/agent" });
    const pushed = push.steps[runs(push.steps, "scripts/release/prep/push.mjs")];
    expect(pushed.env).toEqual({
      GH_TOKEN: "${{ steps.app-token.outputs.token }}",
      GH_REPO: "${{ github.repository }}",
      RELEASE_PREP_AGENT_PULL: "${{ needs.agent.outputs.pull }}",
      RELEASE_PREP_AGENT_HEAD: "${{ needs.agent.outputs.head }}",
      RELEASE_PREP_AGENT_STABLE: "${{ needs.agent.outputs.stable }}",
      RELEASE_PREP_AGENT_KIND: "${{ needs.agent.outputs.kind }}",
      RELEASE_PREP_AGENT_REASON: "${{ needs.agent.outputs.reason }}",
      RELEASE_PREP_AGENT_WATERMARK: "${{ needs.agent.outputs.watermark }}",
      RELEASE_PREP_AGENT_ENTRIES_BEHIND: "${{ needs.agent.outputs.entries-behind }}",
      RELEASE_PREP_AGENT_ENTRIES_COMPLETE: "${{ needs.agent.outputs.entries-complete }}",
      RELEASE_PREP_AGENT_PRS_COMPLETE: "${{ needs.agent.outputs.prs-complete }}",
      // The dispatch's own inputs, not the agent job's: a full or entries kind they did not ask for is refused.
      RELEASE_PREP_FULL: "${{ inputs.full }}",
      RELEASE_PREP_ENTRIES: "${{ inputs.entries }}",
    });
    expect(pushed.env.RELEASE_PREP_REMOTE).toBeUndefined();
    expect(pushed.run).toContain('RELEASE_PREP_REMOTE="https://x-access-token:${GH_TOKEN}@github.com/${GITHUB_REPOSITORY}.git"');
    expect(pushed.run).toContain('node scripts/release/prep/push.mjs "$RUNNER_TEMP/out" "$RUNNER_TEMP/agent"');
    expect(runs(push.steps, "git config user.name")).toBeLessThan(push.steps.indexOf(pushed));
  });

  it("keeps the applied edit set for the next run only when the push step wrote one, even if writing the comment failed", () => {
    const applied = step(push, "applied");
    expect(applied.if).toBe("always()");
    expect(applied.run).toContain('if [ -f "$RUNNER_TEMP/out/edits.json" ]');
    const [upload] = uploads(push);
    expect(upload.if).toBe("always() && steps.applied.outputs.found == 'true'");
    expect(upload.with).toMatchObject({ name: "release-prep-edits", "retention-days": 90, "if-no-files-found": "error" });
    expect(upload.with.path.trim().split("\n")).toEqual(["${{ runner.temp }}/out/edits.json", "${{ runner.temp }}/out/status.md"]);
  });

  it("pushes only through push.mjs, whose lease is on the head it read: no script pushes, plainly or by force", () => {
    for (const job of Object.values(jobs)) {
      for (const candidate of job.steps) expect(String(candidate.run ?? "")).not.toMatch(/git push|--force/u);
    }
  });

  it("interpolates nothing into a script: every value reaches the shell through env", () => {
    for (const [id, job] of Object.entries(jobs)) {
      for (const candidate of job.steps) expect(String(candidate.run ?? ""), `${id}: ${candidate.name ?? candidate.id}`).not.toContain("${{");
    }
  });
});
