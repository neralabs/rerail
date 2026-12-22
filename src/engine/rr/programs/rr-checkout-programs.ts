/** The daemon prepares current pack selections from the installed catalog and each changed checkout's settings. */
import { CheckoutOwners } from "../../catalog/checkout-owner.js";
import type { RuleCatalog } from "../../catalog/repository-model.js";
import { loadRuleCatalog } from "../../catalog/rule-catalog.js";
import { CheckoutCatalogs, startingCheckout } from "../../code-rule/code-rule-dsl-catalog.js";
import { defaultRerailDatabasePath, defaultRerailHome } from "../../storage/rerail-home.js";
import { activeLocalGroups } from "../rr-local-checks.js";
import { withRuleFilesRead } from "../rr-rule-reads.js";
import { groupProgram, prepareInstalledPacks, prepareLocalProgram, preparingRules, wholePackGroup, type LocalProgram } from "./rr-pack-program.js";
import { prepareRequests } from "./rr-preparation-requests.js";

/** At startup also check packs installed by hand or prepared by a different engine. */
export async function prepareRequestedPrograms(databasePath = defaultRerailDatabasePath(), atStart?: (catalog: RuleCatalog) => void): Promise<void> {
  const home = defaultRerailHome();
  await prepareRequests(home, async folder => {
    if (folder === "") {
      const catalog = await withRuleFilesRead(() => loadRuleCatalog(home));
      atStart?.(catalog);
      return prepareInstalledPacks(home, catalog, [...catalog.packs.values()]);
    }
    // A repository can disable rules or set options that differ from the pack's defaults.
    await preparingRules(`pack rules for ${folder}`, async () => {
      for (const program of await checkoutPrograms(databasePath, folder)) await prepareLocalProgram(home, program, {});
    });
  }, atStart !== undefined);
}

/** Close the database before starting a preparation child. */
async function checkoutPrograms(databasePath: string, folder: string): Promise<LocalProgram[]> {
  const catalogs = new CheckoutCatalogs(databasePath);
  try {
    const root = startingCheckout(new CheckoutOwners(catalogs.database), folder).checkoutRoot;
    await catalogs.prepare(root);
    return activeLocalGroups(catalogs.catalog(root).snapshot().rerailRules).filter(wholePackGroup).map(group => groupProgram(root, group));
  } finally {
    catalogs.close();
  }
}
