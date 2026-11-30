// The option values a pack's rules are scored at on their tools' recorded fixtures: each port's `config` in the pack's
// conformance.json (conformance/languages/pack.ts), which the conformance check applies before it compiles the port.
// A tool's findings were recorded at those settings, so the shippability bar and the translation suite score the
// fixtures corpus at them too; every other corpus is scored at the documents' own defaults.

import { existsSync, readFileSync } from "node:fs";
import { basename } from "node:path";

/** Option name to value, as a rule setting's `config` sets them. */
export type PortConfig = Record<string, unknown>;

/**
 * Each configured rule's `config`, by rule file name less `.json` (the rule id), from the conformance.json at `path`;
 * empty where there is none. A rule two ports configure differently is an error: one run scores a rule once.
 */
export function portConfigs(path: string): Map<string, PortConfig> {
  const configs = new Map<string, PortConfig>();
  if (!existsSync(path)) return configs;
  const ports = (JSON.parse(readFileSync(path, "utf8")) as { rules: { policy: string; config?: PortConfig }[] }).rules;
  for (const port of ports.filter((candidate): candidate is { policy: string; config: PortConfig } => candidate.config !== undefined)) {
    const rule = basename(port.policy).replace(/\.json$/u, "");
    const other = configs.get(rule);
    if (other !== undefined && JSON.stringify(other) !== JSON.stringify(port.config)) throw new Error(`${path}: ports of ${rule} set different config`);
    configs.set(rule, port.config);
  }
  return configs;
}

/** The one `config` all of `rules` are scored at (undefined for none), for an engine run that gives every rule the same. */
export function sharedConfig(configs: ReadonlyMap<string, PortConfig>, rules: Iterable<string>): PortConfig | undefined {
  const keys = new Set([...rules].map((rule) => JSON.stringify(configs.get(rule) ?? null)));
  if (keys.size > 1) throw new Error(`the rules are scored at different config (${[...keys].join(", ")}), which one run cannot give`);
  const [only] = keys;
  return only === undefined || only === "null" ? undefined : (JSON.parse(only) as PortConfig);
}
