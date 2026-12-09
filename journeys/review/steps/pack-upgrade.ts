/** The pack-upgrade journey's steps (`journeys/flows/pack-upgrade.journey.ts`). */
import { click, installing, typed } from "../budgets.js";
import type { JourneySpec } from "../types.js";

export const packUpgrade: JourneySpec = {
  id: "pack-upgrade",
  title: "A published pack added at an earlier version, updated and removed",
  who: "A developer who keeps a rule pack in a repository up to date.",
  goal: "Add a pack, update it to its newest version, and remove it, with the repository's rules following each change.",
  steps: [
    {
      id: "add",
      title: "rerail packs add an earlier version",
      where: "Terminal",
      input: { kind: "command", text: "rerail packs add <pack>@<earlier version>" },
      did: "Ran rerail packs add with the pack and an earlier version of it.",
      expected: "The pack installed at that version, added to the repository, and its rules on.",
      budget: installing,
    },
    {
      id: "added-page",
      title: "Rule packs shows the earlier version",
      where: "Dashboard",
      input: { kind: "click", text: "Opens Rule packs" },
      did: "Opened the dashboard's Rule packs page.",
      expected: "The pack added, at the earlier version.",
      budget: click,
    },
    {
      id: "update",
      title: "rerail packs update",
      where: "Terminal",
      input: { kind: "command", text: "rerail packs update" },
      did: "Ran rerail packs update.",
      expected: "The pack updated to its newest version, still added, with its rules.",
      budget: installing,
    },
    {
      id: "updated-page",
      title: "Rule packs shows the new version",
      where: "Dashboard",
      input: { kind: "click", text: "Opens Rule packs again" },
      did: "Opened the Rule packs page again.",
      expected: "The pack added, at the new version.",
      budget: click,
    },
    {
      id: "remove",
      title: "rerail packs remove",
      where: "Terminal",
      input: { kind: "command", text: "rerail packs remove <pack>" },
      did: "Ran rerail packs remove with the pack's id.",
      expected: "The pack removed, and its rules gone from the repository.",
      budget: typed,
    },
  ],
};
