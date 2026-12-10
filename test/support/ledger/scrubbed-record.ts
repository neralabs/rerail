import { readFile, writeFile } from "node:fs/promises";
import { basename } from "node:path";
import { SESSION_RECORD_STORES } from "../../../src/runtime/index.js";

/**
 * Writes the file a hook keeps at `path` again in the form of the store whose files end as its name does, as `rerail
 * scrub` writes a file it changes; with `token`, after a hand edit put it under a key of its own (an item more in a
 * list). It writes every file, where the command leaves one its form does not change as it is: a case about a file's
 * bytes runs the command.
 */
export async function rewrittenAsScrubbed(path: string, token?: string): Promise<void> {
  const store = SESSION_RECORD_STORES.find(each => each.folder === "held" && basename(path).endsWith(each.file));
  if (store === undefined || store.kind === "fixed") throw new Error(`no store with a form holds ${path}`);
  const held: unknown = JSON.parse(await readFile(path, "utf8"));
  const added = { note: `key ${token}` };
  const edited = token === undefined ? held : Array.isArray(held) ? [...held, added] : { ...(held as object), ...added };
  await writeFile(path, JSON.stringify(store.form(edited)));
}
