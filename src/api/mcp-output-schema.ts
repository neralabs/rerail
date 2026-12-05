import { z } from "zod";
import { codeRuleSchema } from "../engine/code-rule/code-rule-schema.js";

/**
 * The code rule document with its name: the OpenAPI document's component of that name (`COMPONENTS` in `http.ts` takes
 * it from here) and the definition of that name an MCP tool's output schema declares open. Written out, the document is
 * most of each output schema that holds a code rule, and an MCP client compiles a check of every listed output schema,
 * each by itself, at each listing.
 */
export const CODE_RULE_DOCUMENT: readonly [z.ZodType, string] = [codeRuleSchema, "CodeRule"];

const OPEN_NAME = CODE_RULE_DOCUMENT[1];
const OPEN_ID = new Map<z.core.$ZodType, string>([CODE_RULE_DOCUMENT]);

/**
 * The code rule document's definition in a tool's output schema: any object. The listing declares the document's shape
 * once, in `library_rules_upsert`'s input schema, which a client does not compile; the SDK's server checks each answer
 * against the whole document before it sends it.
 */
const OPEN_DOCUMENT = {
  type: "object",
  description: "A code rule document (rerail.policy/v1), open here: library_rules_upsert's input schema gives its shape, and the daemon checks each answer against it before it answers.",
} as const;

/** zod's metadata of each schema (its description), with the code rule document's id: zod writes a schema with an id once, as a definition of that name. */
class OpenDocumentId extends z.core.$ZodRegistry<z.GlobalMeta> {
  override get<S extends z.core.$ZodType>(schema: S): z.core.$replace<z.GlobalMeta, S> | undefined {
    const meta = z.globalRegistry.get(schema);
    const id = OPEN_ID.get(schema);
    return id === undefined ? meta : { ...meta, id };
  }
}

const openDocumentId = new OpenDocumentId();

const DEFINITION = "#/definitions/";

/**
 * A tool's output schema as its MCP listing declares it: draft-7 JSON Schema in its output form, as the SDK writes it,
 * but with the code rule document as one definition declared open at its root, and the definitions only the document
 * reached left out. A client then compiles each answer's check of the record around a rule, not the rule's grammar again
 * for each tool. A schema that holds no code rule is as the SDK writes it.
 */
export function toolOutputJsonSchema(output: z.ZodType): Record<string, unknown> {
  const json: Record<string, unknown> = z.toJSONSchema(output, { target: "draft-7", io: "output", metadata: openDocumentId });
  const definitions = json["definitions"];
  if (!isRecord(definitions) || !(OPEN_NAME in definitions)) return json;
  definitions[OPEN_NAME] = { ...OPEN_DOCUMENT };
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
