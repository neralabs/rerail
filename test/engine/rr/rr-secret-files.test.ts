import { mkdirSync, mkdtempSync, realpathSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { runRerailPolicies } from "../../../src/engine/rr/rr-runner.js";
import { removeFolder } from "../../support/platform/remove-folder.js";

/** Made-up key text, assembled so no secret scanner takes this file for one holding a key. */
const KEY = ["-----BEGIN", "PRIVATE KEY-----", "NOTAREALKEY0000"].join(" ");

/**
 * A cross-file rule: its finding is at every JSON document (`package.json` among them), its message a string of any
 * document that starts as a key does. Which file the text came from is not the finding's.
 */
const QUOTING = `.policy "rr-secret-quoting" revision 1
.language json
.mode steer
.violation Leak(at: node, x: symbol) "Unused value {x}"
Leak(n, x) :- kind(n, "document"), kind(s, "string"), text(s, x), prefix("\\"-----BEGIN", x).
`;

const roots: string[] = [];

afterEach(async () => {
  await Promise.all(roots.splice(0).map(root => removeFolder(root)));
});

function folder(files: Record<string, string>): string {
  const root = realpathSync(mkdtempSync(join(tmpdir(), "rr-secret-files-")));
  roots.push(root);
  for (const [path, text] of Object.entries(files)) {
    mkdirSync(join(root, path, ".."), { recursive: true });
    writeFileSync(join(root, path), text);
  }
  return root;
}

describe("a .rerail run over a checkout holding a secret-like file", () => {
  it("reads no file named like one holding secrets, so no finding anywhere quotes its text", async () => {
    const root = folder({
      "package.json": "{\"name\": \"app\"}\n",
      "config/service-account.json": `{"private_key": "${KEY}"}\n`,
      "config/app.json": "{\"note\": \"-----BEGIN here is fine\"}\n",
    });
    const rules = folder({ "quoting.rerail": QUOTING });
    const outcome = await runRerailPolicies({ root, policies: [join(rules, "quoting.rerail")] });
    if (outcome.status !== "completed") throw new Error(`the run did not complete: ${JSON.stringify(outcome)}`);
    expect(outcome.failures).toEqual([]);
    // The ordinary file's string is quoted at every document the run read; the key file's at none, nor is it read.
    expect(outcome.findings.length).toBeGreaterThan(0);
    expect(outcome.findings.every(finding => finding.message.includes("here is fine"))).toBe(true);
    expect(JSON.stringify(outcome.findings)).not.toContain("NOTAREALKEY");
    expect(outcome.findings.map(finding => finding.path)).not.toContain("config/service-account.json");
  });
});
