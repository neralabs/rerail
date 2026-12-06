import type { ConversationRuleSource } from "../code-rule/code-rule-dsl-catalog.js";
import type { RerailToolCallRule } from "../rr/rr-tool-calls.js";
import type { ConversationRuleRegistry } from "./registry.js";
import type { ConversationRule } from "./rule-schema.js";
import { stableJsonText } from "../stable-json.js";

/**
 * Keeps a session's configured conversation rules synchronized without disturbing session-local
 * mutations or delivery repeat state. Publishes only successfully loaded identity. The rules written in `.rerail` that
 * read tool calls are kept beside the registry (`toolCallRules`): the `.rerail` runner runs them at each call. They are
 * read again when the configuration changes (`sourceSignature`), or when a rule file was read since (`readings`): a
 * rule left out while the daemon read its file loads once that read is done.
 */
export class LiveConversationRules {
  readonly #source: ConversationRuleSource;
  readonly #registry: ConversationRuleRegistry;
  /** Every rule this sync put into the registry, by id, with its stable JSON. */
  readonly #managed = new Map<string, string>();
  sourceSignature = "";
  /** The rule files' readings the rules were last read with (`ConversationRuleSource.readings`). */
  #readings = -1;
  /** The configured rules written in `.rerail` that read tool calls, as last loaded. */
  toolCallRules: readonly RerailToolCallRule[] = [];

  constructor(source: ConversationRuleSource, registry: ConversationRuleRegistry) {
    this.#source = source;
    this.#registry = registry;
  }

  /** The session-start load: replace the registry's rules with the configured set. */
  prime(): void {
    const readings = this.#source.readings();
    const sourceSignature = this.#source.signature();
    const rules = this.#source.rules();
    this.#registry.replace(rules);
    this.#managed.clear();
    for (const rule of rules) this.#managed.set(rule.id, stable(rule));
    this.toolCallRules = this.#source.toolCallRules();
    this.sourceSignature = sourceSignature;
    this.#readings = readings;
  }

  /** The configured `.rerail` tool-call rules read again: whether they changed. */
  #refreshToolCallRules(): boolean {
    const rules = this.#source.toolCallRules();
    const changed = stableJsonText(rules) !== stableJsonText(this.toolCallRules);
    this.toolCallRules = rules;
    return changed;
  }

  /** Apply what changed in the configuration, or in the rule files' readings, since the last look. Returns whether the rules changed. */
  refresh(): boolean {
    const readings = this.#source.readings();
    const sourceSignature = this.#source.signature();
    if (sourceSignature === this.sourceSignature && readings === this.#readings) return false;
    let changed = this.#refreshToolCallRules();
    const rules = this.#source.rules();
    const next = new Map(rules.map(rule => [rule.id, stable(rule)] as const));
    for (const rule of rules) {
      if (this.#managed.get(rule.id) === next.get(rule.id)) continue;
      this.#registry.upsert(rule, { replace: true });
      changed = true;
    }
    const gone = [...this.#managed.keys()].filter(id => !next.has(id));
    if (gone.length > 0) {
      // Switched off, not forgotten: a `once` rule that already fired must not fire again when re-enabled.
      this.#registry.remove(gone, { forgetDelivery: false });
      changed = true;
    }
    this.#managed.clear();
    for (const [id, text] of next) this.#managed.set(id, text);
    this.sourceSignature = sourceSignature;
    this.#readings = readings;
    return changed;
  }

  close(): void {
    this.#source.close();
  }
}

function stable(rule: ConversationRule): string {
  const text = stableJsonText(rule);
  if (text === undefined) throw new Error(`Cosine rule ${rule.id} is not JSON representable`);
  return text;
}
