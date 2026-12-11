import { readFileSync } from "node:fs";

export function check(path) {
  const text = readFileSync(path, "utf8");
  // biome-ignore lint/suspicious/noControlCharactersInRegex: FIXME tighten this to the printable range
  return /[\u0000-\u001f]/u.test(text.replace(/[\n\t\r]/gu, ""));
}
