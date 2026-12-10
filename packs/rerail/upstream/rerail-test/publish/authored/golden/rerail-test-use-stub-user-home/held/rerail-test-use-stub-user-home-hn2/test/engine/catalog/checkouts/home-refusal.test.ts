import { mkdtempSync, rmSync, existsSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { openRerailDatabase } from "../../../../src/engine/database.js";
import { recordCheckout } from "../../../../src/engine/catalog/checkouts/record.js";
import { stubUserHome } from "../../../support/user-home.js";

describe("recording the home folder itself", () => {
  let base: string;

  beforeEach(() => {
    base = mkdtempSync(join(tmpdir(), "rerail-home-"));
  });

  afterEach(() => {
    vi.unstubAllEnvs();
    rmSync(base, { recursive: true, force: true });
  });

  it("refuses to record a plain folder that is the user's home", () => {
    const homeDir = join(base, "me");
    const store = openRerailDatabase(join(base, "store.sqlite"));
    stubUserHome(homeDir);
    try {
      expect(() => recordCheckout(store, homeDir, "person")).toThrow(/home folder/u);
      expect(existsSync(join(homeDir, ".rerail"))).toBe(false);
    } finally {
      store.$client.close();
    }
  });
});
