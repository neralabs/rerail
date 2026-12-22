import { mkdtempSync } from "node:fs";
import { join } from "node:path";
import { expect, type MockInstance, vi } from "vitest";
import * as requests from "../../../../src/engine/rr/programs/rr-preparation-requests.js";
import { CheckoutCatalogs } from "../../../../src/engine/code-rule/code-rule-dsl-catalog.js";
import { localProgram, programKey } from "../../../../src/engine/rr/programs/rr-pack-program.js";
import { restoreImage } from "../../../../src/engine/rr/programs/rr-program-image.js";
import { defaultRerailHome } from "../../../../src/engine/storage/rerail-home.js";

/** Run either side of the daemon's handoff without starting a second process in command tests. */
export { prepareRequestedPrograms } from "../../../../src/engine/rr/programs/rr-checkout-programs.js";
export { requestPreparation } from "../../../../src/engine/rr/programs/rr-preparation-requests.js";

/** Calls `seen` with each request's checkout as the request lands, before it is left: a running daemon reads it then. */
export function onPreparationRequest(seen: (folder: string | undefined) => void): MockInstance<typeof requests.requestPreparation> {
  const leave = requests.requestPreparation;
  return vi.spyOn(requests, "requestPreparation").mockImplementation((home, folder) => {
    seen(folder);
    leave(home, folder);
  });
}

/** Each fixture has one installed pack with active file-local rules. A fresh checkout must find its exact image. */
export async function expectStoredProgram(root: string, databasePath?: string): Promise<void> {
  const catalogs = new CheckoutCatalogs(databasePath);
  try {
    await catalogs.prepare(root);
    const rules = catalogs.catalog(root).snapshot().rerailRules.filter(rule =>
      rule.fileLocal && rule.provenance.source.kind === "pack" && rule.placement.some(entry => entry.mode !== null));
    expect(rules.length).toBeGreaterThan(0);
    const key = programKey(localProgram(rules))!;
    const worker = mkdtempSync(join(root, "worker-"));
    expect(await restoreImage(defaultRerailHome(), key, worker)).toBe(join(worker, "program"));
  } finally {
    catalogs.close();
  }
}
