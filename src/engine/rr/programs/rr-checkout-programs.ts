/** Prepare, from a command or a setting's change, the stored programs a checkout's sessions will ask for, before any session opens it. */
import { CheckoutOwners } from "../../catalog/checkout-owner.js";
import { CheckoutCatalogs, startingCheckout } from "../../code-rule/code-rule-dsl-catalog.js";
import { activeLocalGroups } from "../rr-local-checks.js";
import { localProgram, prepareLocalProgram, preparingRules, wholePackGroup, type LocalProgram } from "./rr-pack-program.js";

/**
 * The programs the checkout holding `folder` runs, prepared as its sessions' openings would ask for them, in the Rerail
 * home `home` whose database is `databasePath`. A repository whose rule settings move a pack rule off the pack's own
 * (its lint config's, say) runs another program than the one installation stored, and so do its smaller packs together
 * (`localGroups`). Set-up, `rerail packs add`, `rerail packs calibrate`, `rerail rules import`, dashboard writes and
 * copies of By Rerail rules prepare it here rather than on the repository's first edit.
 */
export async function prepareCheckoutPrograms(
  databasePath: string, folder: string, home: string, stderr: { write(text: string): unknown } = process.stderr,
): Promise<void> {
  await preparingRules(`pack rules for ${folder}`, async () => {
    for (const program of await checkoutPrograms(databasePath, folder)) await prepareLocalProgram(home, program, {});
  }, stderr);
}

/** The packs' programs of the checkout holding `folder`, read with the database closed again before any is prepared. */
async function checkoutPrograms(databasePath: string, folder: string): Promise<LocalProgram[]> {
  const catalogs = new CheckoutCatalogs(databasePath);
  try {
    const root = startingCheckout(new CheckoutOwners(catalogs.database), folder).checkoutRoot;
    await catalogs.prepare(root);
    return activeLocalGroups(catalogs.catalog(root).snapshot().rerailRules).filter(wholePackGroup).map(group => localProgram(group));
  } finally {
    catalogs.close();
  }
}
