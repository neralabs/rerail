/**
 * The engine `loads` judges a rule document on: this checkout's own, its TypeScript modules imported from
 * src/engine/index.ts and its native binding loaded the way the rest of conformance/ loads it. `loads` therefore means
 * "compiles and loads on this commit's engine"; nothing is pinned, fetched or built here.
 */
import { readFileSync } from "node:fs";
import { join } from "node:path";
import {
  bundledCodeRuleDslDirectory,
  codeRuleSchema,
  findDuplicateJsonKeys,
  loadPackRuleDocuments,
  loadNativeBinding,
  type RrDescription,
  stableJsonText,
} from "../../../src/engine/index.js";

interface ZodLike {
  safeParse(value: unknown): { success: true; data: unknown } | { success: false; error: { issues: readonly { path: readonly PropertyKey[]; message: string }[] } };
}

/** The rerail modules `loads` calls, from src/engine/index.ts. */
export interface RerailModules {
  findDuplicateJsonKeys(text: string): { pointer: string; key: string }[];
  codeRuleSchema: ZodLike;
  stableJsonText(value: unknown): string | undefined;
  /** Each pack directory's `rules/*.json`, read as rerail reads the packs it loads. */
  loadPackRuleDocuments(packs: readonly string[]): { kind: string; rule: { id: string } }[];
}

export interface CompiledPolicy {
  canonicalJson: string;
  inScope(path: string): boolean;
}

export interface Engine {
  rerail: RerailModules;
  compile(text: string): CompiledPolicy;
  /** Each `.rerail` file of `paths` read with its includes and checked, nothing run (`describeRr`): a row per path. */
  describe(paths: readonly string[]): RrDescription[];
}

/** This checkout's engine, the one `loads` judges every rule on. */
export function loadEngine(): Engine {
  const runtime = loadNativeBinding().CodeRuleDslRuntime;
  const capabilities = readFileSync(join(bundledCodeRuleDslDirectory(), "capabilities.json"), "utf8");
  return {
    rerail: { findDuplicateJsonKeys, codeRuleSchema, stableJsonText, loadPackRuleDocuments },
    compile(text) {
      const compiled = runtime.compile(text, "json", capabilities);
      return { canonicalJson: compiled.canonicalJson(), inScope: (path) => compiled.inScope(path) };
    },
    describe: (paths) => JSON.parse(runtime.describeRr(JSON.stringify(paths))) as RrDescription[],
  };
}
