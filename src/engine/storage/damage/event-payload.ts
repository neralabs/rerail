import { deserialize } from "node:v8";
import { stableJsonText } from "../../stable-json.js";

/** What goes in `events.payload_json` when only the binary copy can hold the payload. */
export const V8_ONLY_PAYLOAD = JSON.stringify({ encoding: "node:v8" });

export function payloadText(payload: unknown): string {
  return stableJsonText(payload) ?? V8_ONLY_PAYLOAD;
}

/** A readable copy can itself hold `undefined`. Only a failed decode returns no value. */
export function eventCopy(bytes: Uint8Array): { value: unknown } | undefined {
  try {
    return { value: deserialize(bytes) };
  } catch {
    return undefined;
  }
}
