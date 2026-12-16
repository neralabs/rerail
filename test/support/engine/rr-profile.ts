import { mkdirSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { expect, vi } from "vitest";

/** Read only this request's program reports, including groups that ran after the first one. */
export function profileRequests(directory: string): () => string[] {
  mkdirSync(directory);
  vi.stubEnv("RERAIL_PROFILE", directory);
  vi.stubEnv("RERAIL_PROFILE_EACH", "1");
  const read = new Set<string>();
  return () => {
    const fresh = readdirSync(directory, { recursive: true, encoding: "utf8" }).filter(name => name.endsWith("profile.txt") && !read.has(name));
    expect(fresh.length).toBeGreaterThan(0);
    return fresh.flatMap(name => {
      read.add(name);
      return readFileSync(join(directory, name), "utf8").split("\n");
    });
  };
}
