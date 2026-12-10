import { readFileSync } from "node:fs";
import { join } from "node:path";

export interface Loaded { readonly id: string; readonly body: string; readonly size: number }

export function loadPolicyFile(root: string, id: string): Loaded | undefined {
  const path = join(root, "policies", `${id}.rerail`);
  let body: string;
  try {
    body = readFileSync(path, "utf8");
  } catch {
    return undefined;
  }
  if (body.length === 0) return undefined;
  const trimmed = body.replace(/\r\n/gu, "\n").trimEnd();
  if (!trimmed.startsWith(".policy")) {
    throw new Error(`policy ${id} does not start with .policy`);
  }
  const size = Buffer.byteLength(trimmed, "utf8");
  if (size > 1_000_000) throw new Error(`policy ${id} is too large`);
  return { id, body: trimmed, size };
}

export function loadPackFile(root: string, id: string): Loaded | undefined {
  const path = join(root, "packs", `${id}.rerail`);
  let body: string;
  try {
    body = readFileSync(path, "utf8");
  } catch {
    return undefined;
  }
  if (body.length === 0) return undefined;
  const trimmed = body.replace(/\r\n/gu, "\n").trimEnd();
  if (!trimmed.startsWith(".policy")) {
    throw new Error(`pack ${id} does not start with .policy`);
  }
  const size = Buffer.byteLength(trimmed, "utf8");
  if (size > 1_000_000) throw new Error(`pack ${id} is too large`);
  return { id, body: trimmed, size };
}
