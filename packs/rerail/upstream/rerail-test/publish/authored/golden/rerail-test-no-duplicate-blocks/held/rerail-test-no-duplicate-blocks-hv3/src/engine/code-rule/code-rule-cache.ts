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
    this.clock += 1;
    const hit = this.asts.get(key);
    if (hit !== undefined) {
      hit.touched = this.clock;
      return hit.value;
    }
    if (this.asts.size >= this.limit) {
      let oldestKey: string | undefined;
      let oldest = Number.POSITIVE_INFINITY;
      for (const [candidate, entry] of this.asts) {
        if (entry.touched < oldest) { oldest = entry.touched; oldestKey = candidate; }
      }
      if (oldestKey !== undefined) this.asts.delete(oldestKey);
    }
    const value = build();
    this.asts.set(key, { value, touched: this.clock });
    return value;
  }

  getParsed(key: string, build: () => CodeRuleParsed): CodeRuleParsed {
    this.clock += 1;
    const hit = this.parsed.get(key);
    if (hit !== undefined) {
      hit.touched = this.clock;
      return hit.value;
    }
    if (this.parsed.size >= this.limit) {
      let oldestKey: string | undefined;
      let oldest = Number.POSITIVE_INFINITY;
      for (const [candidate, entry] of this.parsed) {
        if (entry.touched < oldest) { oldest = entry.touched; oldestKey = candidate; }
      }
      if (oldestKey !== undefined) this.parsed.delete(oldestKey);
    }
    const value = build();
    this.parsed.set(key, { value, touched: this.clock });
    return value;
  }
}
