import { z } from "zod";
import type { CodeRuleDslFix, CodeRuleDslSuggestion } from "./code-rule-dsl";
import { codeRuleAstRuleSchema, metavariableName } from "./code-rule-schema";

const text = z.string().min(1);

const editShape = {
  insertBefore: text.optional(),
  insertAfter: text.optional(),
  remove: z.boolean().optional(),
  expandStart: codeRuleAstRuleSchema.optional(),
  expandEnd: codeRuleAstRuleSchema.optional(),
  target: metavariableName.optional(),
  indent: z.enum(["keep", "strip", "reflow"]).optional(),
  trailingNewline: z.boolean().optional(),
  transforms: z.record(metavariableName, z.object({ substring: z.object({ start: z.number().int(), end: z.number().int() }).strict() }).strict()).optional(),
  joinWith: z.string().max(16).optional(),
};

export const codeRuleFixSchema = z
  .object({ replace: text.optional(), ...editShape })
  .strict()
  .refine(fix => fix.replace !== undefined || fix.remove === true || fix.insertBefore !== undefined || fix.insertAfter !== undefined, "A fix must edit something.") as unknown as z.ZodType<CodeRuleDslFix>;

export const codeRuleSuggestionSchema = z
  .object({ title: text, replacement: text.optional(), ...editShape })
  .strict() as unknown as z.ZodType<CodeRuleDslSuggestion>;
