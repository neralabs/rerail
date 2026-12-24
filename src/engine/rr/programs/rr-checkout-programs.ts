/** The daemon prepares current pack selections from the installed catalog and each changed checkout's settings. */
import { CheckoutOwners } from "../../catalog/checkout-owner.js";
import { listedCheckoutStates, listRepositories } from "../../catalog/repository-registry.js";
import type { RuleCatalog } from "../../catalog/repository-model.js";
import { checkoutsOnDisk } from "../../catalog/repository-rules/recorded-rules.js";
import { loadRuleCatalog } from "../../catalog/rule-catalog.js";
import { CheckoutCatalogs, startingCheckout } from "../../code-rule/code-rule-dsl-catalog.js";
import { openRerailDatabase } from "../../storage/database.js";
import { defaultRerailDatabasePath, defaultRerailHome } from "../../storage/rerail-home.js";
import { activeLocalGroups } from "../rr-local-checks.js";
import { withRuleFilesRead } from "../rr-rule-reads.js";
import { groupProgram, largeProgram, prepareInstalledPacks, prepareLocalProgram, preparingRules, wholePackGroup, type LocalProgram } from "./rr-pack-program.js";
import { prepareRequests } from "./rr-preparation-requests.js";

/**
 * At startup, the programs of the checkouts where Rerail runs, with each one's settings, so one prepared by another
 * engine before an update is ready before its next session; a pack that no such checkout turns on costs nothing until
 * a command asks for it. Then the requests commands left while no daemon read them. `launcher`: the folder of the
 * session whose hook launched the daemon. That session opens next, and its opening asks for its checkout's small
 * programs once its warm-up has ended (`RerailLocalChecks.warm`), so the start leaves those to it.
 */
export async function prepareRequestedPrograms(databasePath = defaultRerailDatabasePath(), atStart?: (catalog: RuleCatalog) => void, launcher?: string): Promise<void> {
  const home = defaultRerailHome();
  if (atStart !== undefined) atStart(await withRuleFilesRead(() => loadRuleCatalog(home)));
  await prepareRequests(home, async folder => {
    if (folder === "") {
      const catalog = await withRuleFilesRead(() => loadRuleCatalog(home));
      return prepareInstalledPacks(home, catalog, [...catalog.packs.values()]);
    }
    // A repository can disable rules or set options that differ from the pack's defaults.
    await preparingRules(`pack rules for ${folder}`, async () => {
      for (const program of await checkoutPrograms(databasePath, folder, launcher)) await prepareLocalProgram(home, program, {});
    });
  }, atStart === undefined ? [] : startedCheckouts(databasePath));
}

/** The accepted checkouts on disk of the set-up repositories, where Rerail is started. */
function startedCheckouts(databasePath: string): string[] {
  const database = openRerailDatabase(databasePath, { readonly: true });
  try {
    return listRepositories(database).flatMap(repository => {
      const state = listedCheckoutStates(repository);
      return checkoutsOnDisk(database, repository.repositoryKey).map(row => row.checkoutPath).filter(path => {
        const { status } = state(path);
        return status.setUp && status.started;
      });
    });
  } finally {
    database.$client.close();
  }
}

/** Close the database before starting a preparation child. The launcher's checkout gives its large programs alone. */
async function checkoutPrograms(databasePath: string, folder: string, launcher: string | undefined): Promise<LocalProgram[]> {
  const catalogs = new CheckoutCatalogs(databasePath);
  try {
    const owners = new CheckoutOwners(catalogs.database);
    const root = startingCheckout(owners, folder).checkoutRoot;
    await catalogs.prepare(root);
    const launched = launcher !== undefined && startingCheckout(owners, launcher).checkoutRoot === root;
    const groups = activeLocalGroups(catalogs.catalog(root).snapshot().rerailRules).filter(wholePackGroup);
    return groups.filter(group => !launched || largeProgram(group)).map(group => groupProgram(root, group));
  } finally {
    catalogs.close();
  }
}
