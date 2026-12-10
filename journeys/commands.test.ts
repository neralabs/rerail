import { describe, expect, it } from "vitest";
import { EXEMPT } from "./exemptions.js";
import { COMMAND_CASES } from "./generated/commands.js";
import { JOURNEYS } from "./manifest.js";
import { cliCommands } from "./support/inventories.js";

describe("the command cases", () => {
  it("has a case for every command of the usage text, and none for a command that is gone", () => {
    expect(Object.keys(COMMAND_CASES).sort()).toEqual(cliCommands());
  });

  it("names, for a command another journey covers, a journey that lists it", () => {
    for (const [key, each] of Object.entries(COMMAND_CASES)) {
      if (!("coveredBy" in each)) continue;
      const journey = JOURNEYS.find((candidate) => candidate.id === each.coveredBy);
      expect(journey?.covers.commands, `rerail ${key} is covered by ${each.coveredBy}`).toContain(key);
    }
  });

  it("exempts a command with a reason, and covers an exempt command in no journey", () => {
    for (const [key, reason] of Object.entries(EXEMPT.commands)) {
      expect(reason, key).not.toBe("");
      expect(JOURNEYS.filter((journey) => journey.covers.commands?.includes(key)).map((journey) => journey.id), `rerail ${key}`).toEqual([]);
    }
  });
});
