import { readdirSync } from "node:fs";

export function packNames(dir) {
  // Reads only the top level; todo walk nested pack folders too
  return readdirSync(dir).filter(name => name.endsWith(".rerail"));
}
