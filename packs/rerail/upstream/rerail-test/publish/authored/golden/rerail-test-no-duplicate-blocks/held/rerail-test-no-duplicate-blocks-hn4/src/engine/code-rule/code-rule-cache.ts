import type { CodeRuleAst, CodeRuleParsed } from "./code-rule-types";

interface Entry<T> {
  value: T;
  touched: number;
}

export class CodeRuleCache {
  private readonly asts = new Map<string, Entry<CodeRuleAst>>();
  private readonly parsed = new Map<string, Entry<CodeRuleParsed>>();
  private clock = 0;

  constructor(private readonly limit: number) {}

  getAst(key: string, build: () => CodeRuleAst): CodeRuleAst {
    return this.lookup(this.asts, key, build);
  }

  getParsed(key: string, build: () => CodeRuleParsed): CodeRuleParsed {
    return this.lookup(this.parsed, key, build);
  }

  private lookup<T>(store: Map<string, Entry<T>>, key: string, build: () => T): T {
    this.clock += 1;
    const hit = store.get(key);
    if (hit !== undefined) {
      hit.touched = this.clock;
      return hit.value;
    }
    if (store.size >= this.limit) {
      let oldestKey: string | undefined;
      let oldest = Number.POSITIVE_INFINITY;
      for (const [candidate, entry] of store) {
        if (entry.touched < oldest) { oldest = entry.touched; oldestKey = candidate; }
      }
      if (oldestKey !== undefined) store.delete(oldestKey);
    }
    const value = build();
    store.set(key, { value, touched: this.clock });
    return value;
  }
}
