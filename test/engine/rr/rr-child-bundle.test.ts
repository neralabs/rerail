import { once } from "node:events";
import { build } from "esbuild";
import { expect, it } from "vitest";
import { rrBudgets } from "../../../src/engine/rr/rr-budgets.js";
import { startSessionChild } from "../../../src/engine/rr/rr-child-process.js";
import { scriptBundleOptions } from "../../support/build/script-bundle.js";

const CHILD = "src/engine/rr/rr-child.ts";

/**
 * Every read of a `.rerail` rule starts a describing child (`rr-child.ts`), and only a session child opens a stored
 * program. A child evaluates as it starts the modules its entry reaches by static imports: a module reached only by
 * `import()` stays unevaluated in the bundle until it is asked for.
 */
it("starts a describing child without the stored program image module", async () => {
  const { metafile } = await build({ ...await scriptBundleOptions("build:ts", CHILD, "."), write: false, metafile: true, logLevel: "silent" });
  const started = new Set([CHILD]);
  for (const path of started) {
    for (const edge of metafile.inputs[path]?.imports ?? []) {
      if (edge.kind === "import-statement" && edge.external !== true) started.add(edge.path);
    }
  }
  const image = "src/engine/rr/programs/rr-program-image.ts";
  expect([image in metafile.inputs, started.has(image)]).toEqual([true, false]);
}, 60_000);

it("answers a request the session child cannot serve as failed, rather than ending", async () => {
  const { child, removed } = startSessionChild(rrBudgets());
  try {
    // The child also reports its memory over the channel: the answer is the message that names the request.
    const answer = new Promise(resolve => child.on("message", message => {
      if ((message as { id?: unknown }).id === 1) resolve(message);
    }));
    child.send({ id: 1, retireOutput: "out" });
    const answered = await Promise.race([answer, once(child, "exit").then(() => "exited")]);
    expect(answered).toEqual({ id: 1, ok: false, message: "No open .rerail session for this request" });
  } finally {
    child.kill();
    await removed;
  }
}, 60_000);
