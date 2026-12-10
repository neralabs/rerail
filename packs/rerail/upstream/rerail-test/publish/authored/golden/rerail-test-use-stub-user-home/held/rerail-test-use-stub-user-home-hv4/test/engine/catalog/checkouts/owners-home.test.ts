import { mkdtempSync, mkdirSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import { CheckoutOwners } from "../../../../src/engine/catalog/checkouts/owners.js";

const HOME_VARIABLES = ["HOME", "USERPROFILE"] as const;

function pointHomeAt(dir: string): void {
  for (const name of HOME_VARIABLES) {
    vi.stubEnv(name, dir);
  }
}

describe("owners around the home folder", () => {
  const made: string[] = [];

  afterEach(() => {
    vi.unstubAllEnvs();
    for (const dir of made.splice(0)) rmSync(dir, { recursive: true, force: true });
  });

  it("names no owner for a file directly in the home folder", () => {
    const home = mkdtempSync(join(tmpdir(), "rerail-owner-home-"));
    made.push(home);
    mkdirSync(join(home, "docs"));
    pointHomeAt(home);
    const owners = new CheckoutOwners();
    expect(owners.ownerOf(join(home, "docs", "a.txt"))).toBeUndefined();
  });
});
