/** Prepare, from a command, the stored programs a checkout's sessions will ask for, before any session opens it. */
import { CheckoutOwners } from "../../catalog/checkout-owner.js";
import { CheckoutCatalogs, startingCheckout } from "../../code-rule/code-rule-dsl-catalog.js";
import { isOn } from "../rr-local-checks.js";
import { unchangedRules } from "../rr-rule-files.js";
import { fromPacks, localGroups, localProgram, prepareLocalProgram } from "./rr-pack-program.js";

/**
 * The programs the checkout holding `folder` runs, prepared as its sessions' openings would ask for them, in the Rerail
 * home `home` whose database is `databasePath`. A repository whose rule settings move a pack rule off the pack's own
 * (its lint config's, say) runs another program than the one installation stored: set-up and `rerail packs calibrate`
 * prepare it here rather than on the repository's first edit. A program stored already costs only its key.
 */
export async function prepareCheckoutPrograms(databasePath: string, folder: string, home: string): Promise<void> {
  const catalogs = new CheckoutCatalogs(databasePath);
  try {
    const root = startingCheckout(new CheckoutOwners(catalogs.database), folder).checkoutRoot;
    await catalogs.prepare(root);
    const active = catalogs.catalog(root).snapshot().rerailRules.filter(rule => rule.fileLocal === true && isOn(rule));
    for (const group of localGroups(unchangedRules(active).rules).filter(fromPacks)) {
      await prepareLocalProgram(home, localProgram(group), {});
    }
  } finally {
    catalogs.close();
  }
}
