import { describe, expect, it } from "vitest";
import { journeyRun } from "./run.js";

describe("npm run journeys", () => {
  it("names the core under test with --core, in either spelling, and passes everything else to vitest", () => {
    expect(journeyRun(["--core", "0.2.3", "journeys/flows", "-t", "upgrade"])).toEqual({ env: { RERAIL_JOURNEY_CORE: "0.2.3" }, vitest: ["journeys/flows", "-t", "upgrade"] });
    expect(journeyRun(["--core=next"])).toEqual({ env: { RERAIL_JOURNEY_CORE: "next" }, vitest: [] });
    expect(journeyRun(["--core", "0.2.3-next.1"]).env.RERAIL_JOURNEY_CORE).toBe("0.2.3-next.1");
  });

  it("runs the agent tier too with --agent", () => {
    expect(journeyRun(["--agent", "journeys/agent"])).toEqual({ env: { RERAIL_JOURNEY_AGENT: "1" }, vitest: ["journeys/agent"] });
  });

  it("sets nothing without the options, so the run tests core's next", () => {
    expect(journeyRun([])).toEqual({ env: {}, vitest: [] });
  });

  it("refuses a local tarball, which the managed install's signature check refuses, saying to publish it instead", () => {
    for (const tarball of ["./neralabs-rerail-0.2.3.tgz", "file:../rerail.tgz", "C:\\builds\\rerail.tgz"]) {
      expect(() => journeyRun(["--core", tarball])).toThrow(/local tarball has no registry signatures/u);
    }
  });

  it("refuses a --core with no value, or one that is neither a version nor next", () => {
    expect(() => journeyRun(["--core"])).toThrow(/--core needs a value/u);
    expect(() => journeyRun(["--core", "--agent"])).toThrow(/--core needs a value/u);
    expect(() => journeyRun(["--core", "latest"])).toThrow(/published core version or next, not latest/u);
  });
});
