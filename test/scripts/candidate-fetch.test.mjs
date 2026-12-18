// Two journey workers resolve missing refs in the same shallow clone. The local server records fetch overlap and
// delays pack generation so both workers reach it; no network or provider is involved.
import assert from "node:assert/strict";
import { execFile, execFileSync } from "node:child_process";
import { mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { it } from "node:test";
import { pathToFileURL } from "node:url";
import { promisify } from "node:util";
import { removeFolderSync } from "../support/platform/remove-folder.ts";

const run = promisify(execFile);
const moduleUrl = new URL("../../scripts/release/candidates/candidate-set.mjs", import.meta.url).href;

async function withShallowRemote(check) {
  const scratch = mkdtempSync(join(tmpdir(), "candidate-fetch-"));
  try {
    const source = join(scratch, "source"), clone = join(scratch, "clone"), config = join(scratch, "gitconfig");
    writeFileSync(config, "");
    const env = { ...process.env, GIT_CONFIG_GLOBAL: config, GIT_CONFIG_NOSYSTEM: "1", GIT_TERMINAL_PROMPT: "0" };
    const git = (cwd, ...args) => execFileSync("git", args, { cwd, env, encoding: "utf8" }).trim();
    git(scratch, "init", "-q", "--initial-branch=main", source);
    git(source, "config", "user.name", "Journey test");
    git(source, "config", "user.email", "journey@example.invalid");
    git(source, "commit", "-q", "--allow-empty", "-m", "base");
    git(scratch, "clone", "-q", "--depth=1", "--single-branch", pathToFileURL(source).href, clone);
    const commits = [];
    for (const branch of ["one", "two"]) {
      git(source, "checkout", "-q", "-b", branch, "main");
      writeFileSync(join(source, `${branch}.txt`), branch);
      git(source, "add", `${branch}.txt`);
      git(source, "commit", "-q", "-m", branch);
      commits.push(git(source, "rev-parse", "HEAD"));
    }
    // The cached checkout has main's base, not the current main object the workers resolve.
    git(source, "update-ref", "refs/heads/main", commits[0]);
    const packHook = script => {
      const hook = join(scratch, "pack.cjs");
      writeFileSync(hook, script);
      const quote = text => `'${text.replaceAll("\\", "/").replaceAll("'", "'\\''")}'`;
      git(source, "config", "--file", config, "uploadpack.packObjectsHook", `${quote(process.execPath)} ${quote(hook)}`);
    };
    await check({ scratch, clone, commits, env, packHook });
  } finally {
    removeFolderSync(scratch);
  }
}

for (const sameRef of [false, true]) {
  it(`serializes two processes fetching ${sameRef ? "the same main ref" : "different refs"} in one shallow clone`, async () => {
    await withShallowRemote(async ({ scratch, clone, commits, env, packHook }) => {
      const trace = join(scratch, "fetches.jsonl");
      packHook(`const {spawnSync}=require('node:child_process');\nconst {appendFileSync}=require('node:fs');\nconst log=event=>appendFileSync(${JSON.stringify(trace)},JSON.stringify({event,pid:process.pid})+'\\n');\nlog('start');\nAtomics.wait(new Int32Array(new SharedArrayBuffer(4)),0,0,4100);\nconst result=spawnSync(process.argv[2],process.argv.slice(3),{stdio:'inherit'});\nlog('end');\nprocess.exit(result.status??1);\n`);
      const refs = sameRef ? ["main", "main"] : ["one", "two"];
      const code = `import {remoteCommit} from ${JSON.stringify(moduleUrl)}; console.log(await remoteCommit(process.argv[1],process.argv[2]));`;
      const results = await Promise.allSettled(refs.map(ref => run(process.execPath, ["--input-type=module", "-e", code, clone, `refs/heads/${ref}`], { env })));
      for (const [index, result] of results.entries()) {
        assert.equal(result.status, "fulfilled", result.status === "rejected" ? String(result.reason) : "");
        assert.equal(result.value.stdout.trim(), commits[sameRef ? 0 : index]);
      }
      let active = 0, maximum = 0, fetches = 0;
      for (const { event } of readFileSync(trace, "utf8").trim().split("\n").map(line => JSON.parse(line))) {
        if (event === "start") { active++; fetches++; maximum = Math.max(maximum, active); }
        else active--;
      }
      assert.equal(maximum, 1, "one clone never fetches in two processes at once");
      assert.equal(fetches, sameRef ? 1 : 2, "a second waiter reuses an object the first fetched");
    });
  });
}

for (const failForever of [false, true]) {
  it(failForever ? "reports the three failed fetch attempts" : "retries a transient fetch failure before succeeding", async () => {
    await withShallowRemote(async ({ scratch, clone, commits, env, packHook }) => {
      const trace = join(scratch, "attempts.txt");
      packHook(`const {spawnSync}=require('node:child_process');\nconst {appendFileSync,existsSync,readFileSync}=require('node:fs');\nconst trace=${JSON.stringify(trace)};\nconst attempt=existsSync(trace)?readFileSync(trace,'utf8').trim().split('\\n').length+1:1;\nappendFileSync(trace,'fetch\\n');\nif(${failForever ? "true" : "attempt<3"}){process.stderr.write('temporary upload-pack failure\\n');process.exit(1);}\nconst result=spawnSync(process.argv[2],process.argv.slice(3),{stdio:'inherit'});\nprocess.exit(result.status??1);\n`);
      const code = `import {remoteCommit} from ${JSON.stringify(moduleUrl)}; console.log(await remoteCommit(process.argv[1],"refs/heads/one"));`;
      const fetched = run(process.execPath, ["--input-type=module", "-e", code, clone], { env });
      if (failForever) {
        await assert.rejects(fetched, error => {
          assert.match(error.stderr, /failed after 3 attempts/u);
          return true;
        });
      } else {
        assert.equal((await fetched).stdout.trim(), commits[0]);
      }
      assert.equal(readFileSync(trace, "utf8").trim().split("\n").length, 3, "only the fetch is retried, at most three times");
    });
  });
}
