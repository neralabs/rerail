// The limits of Context7's schema (https://context7.com/schema/context7.json) for the fields context7.json uses.
// Context7 skips a list entry the schema refuses and says so only in its own logs, so a rule over the limit goes missing
// without a failure. test/docs/context7.test.ts holds the repository's file to them, and the release-prep notes check
// (notes-check.mjs) holds an edit of it to them.

/** The schema's limits: each rule 1 to 255 characters, at most 50 rules, the description 10 to 500 characters. */
export const CONTEXT7_LIMITS = { rule: { min: 1, max: 255 }, rules: 50, description: { min: 10, max: 500 } };

/** Why string `text`, named `name`, is refused for a length outside `{ min, max }`, or null. */
function lengthRefusal(name, text, { min, max }) {
  if (typeof text !== "string") return `${name} is not a string`;
  return text.length < min || text.length > max ? `${name} has ${text.length} characters, outside ${min} to ${max}` : null;
}

/** Why the `rules` list breaks the limits, one line each. */
function rulesRefusals(rules) {
  if (!Array.isArray(rules)) return ["`rules` is not a list"];
  const count = rules.length > CONTEXT7_LIMITS.rules ? [`has ${rules.length} rules, over ${CONTEXT7_LIMITS.rules}`] : [];
  return [...count, ...rules.map((text, index) => lengthRefusal(`rule ${index + 1}`, text, CONTEXT7_LIMITS.rule))].filter((refusal) => refusal !== null);
}

/** The text of a context7.json parsed as an object, or null when it is not one. */
function parsedObject(text) {
  try {
    const parsed = JSON.parse(text);
    return parsed !== null && typeof parsed === "object" && !Array.isArray(parsed) ? parsed : null;
  } catch {
    return null;
  }
}

/** What in the text of a context7.json breaks the schema's limits, one line each; none when it keeps them. */
export function context7Refusals(text) {
  const parsed = parsedObject(text);
  if (parsed === null) return ["is not a JSON object"];
  const description = lengthRefusal("`description`", parsed.description, CONTEXT7_LIMITS.description);
  return [...rulesRefusals(parsed.rules), ...(description === null ? [] : [description])];
}
