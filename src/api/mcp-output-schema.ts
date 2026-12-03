import { z } from "zod";
import {
  codeRuleAstRelationSchema,
  codeRuleAstRuleSchema,
  codeRuleFormatArgsSchema,
  codeRuleParseSchema,
  codeRulePredicateSchema,
  codeRuleQuerySchema,
  codeRuleUtilitySchema,
} from "../engine/code-rule/code-rule-schema.js";
import { semanticSchemaComponents } from "../engine/code-rule/code-rule-schema-semantic.js";

/**
 * The code rule document's recursive parts (AST rules and their relations, utilities, parsed literals, format
 * arguments, predicates, queries), each with its name: the OpenAPI document's component of that name (`COMPONENTS` in
 * `http.ts` takes them from this list) and the definition of that name an MCP tool's output schema declares open.
 * Written out, they are most of each output schema that holds a code rule, and an MCP client compiles a check of every
 * tool's output schema as it lists the tools.
 */
export const CODE_RULE_PARTS: ReadonlyArray<[z.ZodType, string]> = [
  [codeRuleAstRuleSchema, "PolicyAstRule"],
  [codeRuleUtilitySchema, "PolicyUtility"],
  [codeRuleAstRelationSchema, "PolicyAstRelation"],
  ...semanticSchemaComponents(codeRuleParseSchema, codeRuleFormatArgsSchema),
  [codeRulePredicateSchema, "PolicyPredicate"],
  [codeRuleQuerySchema, "PolicyQuery"],
];

const OPEN_PARTS = new Map<z.core.$ZodType, string>(CODE_RULE_PARTS);

/** The definitions a tool's output schema declares open, by name. */
const OPEN_RULE_PARTS: readonly string[] = [...OPEN_PARTS.values()];

/** An open part's definition: it accepts any value. The SDK's server still checks each answer against the whole schema. */
const OPEN_PART_DESCRIPTION =
  "A recursive part of a code rule document, open here: library_rules_upsert's input schema gives its shape, and the daemon checks each answer against it.";

/** zod's metadata of each schema (its description), with an id for each open part: zod writes a schema with an id once, as a definition of that name. */
class OpenPartIds extends z.core.$ZodRegistry<z.GlobalMeta> {
  override get<S extends z.core.$ZodType>(schema: S): z.core.$replace<z.GlobalMeta, S> | undefined {
    const meta = z.globalRegistry.get(schema);
    const id = OPEN_PARTS.get(schema);
    return id === undefined ? meta : { ...meta, id };
  }
}

const openPartIds = new OpenPartIds();

const DEFINITION = "#/definitions/";

/**
 * A tool's output schema as its MCP listing declares it: draft-7 JSON Schema in its output form, as the SDK writes it,
 * but with the code rule document's recursive parts as definitions declared open, and the definitions only they reached
 * left out. A client then compiles each answer's check from the rule document's own fields down to those parts, not the
 * whole document again for each tool. A schema that holds no such part is as the SDK writes it.
 */
export function toolOutputJsonSchema(output: z.ZodType): Record<string, unknown> {
  const json: Record<string, unknown> = z.toJSONSchema(output, { target: "draft-7", io: "output", metadata: openPartIds });
  const definitions = json["definitions"];
  if (!isRecord(definitions) || !OPEN_RULE_PARTS.some(name => name in definitions)) return json;
  for (const name of OPEN_RULE_PARTS) {
    if (name in definitions) definitions[name] = { description: OPEN_PART_DESCRIPTION };
  }
  json["definitions"] = reachedDefinitions(json, definitions);
  return json;
}

/** The entries of `definitions` that `json`'s body reaches through `$ref`, directly or through another one reached. */
function reachedDefinitions(json: Record<string, unknown>, definitions: Record<string, unknown>): Record<string, unknown> {
  const reached = new Set<string>();
  const pending = Object.entries(json).flatMap(([key, value]) => (key === "definitions" ? [] : references(value)));
  for (let name = pending.pop(); name !== undefined; name = pending.pop()) {
    if (reached.has(name)) continue;
    reached.add(name);
    pending.push(...references(definitions[name]));
  }
  return Object.fromEntries(Object.entries(definitions).filter(([name]) => reached.has(name)));
}

/** The definition names of the `#/definitions/` references in `node`, at any depth. */
function references(node: unknown): string[] {
  if (Array.isArray(node)) return node.flatMap(references);
  if (!isRecord(node)) return [];
  return Object.entries(node).flatMap(([key, value]) => (typeof value === "string" ? definitionName(key, value) : references(value)));
}

/** The definition a `$ref` names, its JSON Pointer escapes undone, as a list of none or one. */
function definitionName(key: string, value: string): string[] {
  if (key !== "$ref" || !value.startsWith(DEFINITION)) return [];
  return [value.slice(DEFINITION.length).replaceAll("~1", "/").replaceAll("~0", "~")];
}

const isRecord = (value: unknown): value is Record<string, unknown> => typeof value === "object" && value !== null && !Array.isArray(value);
