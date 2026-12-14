/** The conformance command line (conformance/languages/cli.ts): the combinations it refuses before scoring anything. */
import { resolve } from "node:path";
import { describe, expect, it } from "vitest";

import { parseCli } from "../../conformance/languages/cli.js";

describe("parseCli", () => {
  it("refuses --check with --pack-dir: the gates judge the repository's packs/, not the directory given", () => {
    expect(() => parseCli(["--check", "--pack-dir", "/tmp/some-pack"])).toThrow(/--check .* does not take --pack-dir/u);
  });

  it("scores a pack directory outside --check", () => {
    // The directory as given, made absolute on this platform.
    expect(parseCli(["--pack-dir", "/tmp/some-pack"]).directories).toEqual([resolve("/tmp/some-pack")]);
  });

  it("takes --request-limit in minutes with --check, as milliseconds", () => {
    expect(parseCli(["--check", "--request-limit", "10"]).requestLimitMs).toBe(600_000);
    expect(parseCli(["--check", "--request-limit", "0.5"]).requestLimitMs).toBe(30_000);
    expect(parseCli(["--check"]).requestLimitMs).toBeUndefined();
  });

  it("refuses a --request-limit that is no minutes above 0, or past what a Node timer holds, which would fire at once", () => {
    for (const limit of ["0", "-1", "abc", "", "Infinity", "35792"]) {
      expect(() => parseCli(["--check", `--request-limit=${limit}`]), limit).toThrow(/--request-limit takes a number of minutes above 0 and at most 35791/u);
    }
    expect(parseCli(["--check", "--request-limit", "35791"]).requestLimitMs).toBe(35_791 * 60_000);
  });

  it("refuses --request-limit without --check", () => {
    expect(() => parseCli(["--pack-dir", "/tmp/some-pack", "--request-limit", "10"])).toThrow(/--request-limit go with --check/u);
  });
});
