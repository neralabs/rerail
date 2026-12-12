import { createRequire } from "node:module";

// A hook needs a digest even on an empty answer. Ask Node for the built-in once, without building its ESM exports.
let loaded: typeof import("node:crypto") | undefined;
function crypto(): typeof import("node:crypto") {
  return loaded ??= createRequire(import.meta.url)("node:crypto");
}

export const createHash: typeof import("node:crypto").createHash = (...args) => crypto().createHash(...args);
export const createHmac: typeof import("node:crypto").createHmac = (...args) => crypto().createHmac(...args);
export const timingSafeEqual: typeof import("node:crypto").timingSafeEqual = (...args) => crypto().timingSafeEqual(...args);
export const randomUUID: typeof import("node:crypto").randomUUID = (...args) => crypto().randomUUID(...args);
export const randomBytes = (size: number): Buffer => crypto().randomBytes(size);
