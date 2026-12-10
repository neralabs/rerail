/**
 * How a reader takes a JSON list Rerail stores as text in a column, so one row whose text a damaged file or a hand edit
 * left costs that row's list, never the page that holds it: the text is parsed once a row (`storedList`), a text that is
 * no JSON array of the list's items reads as none, and the reader names the row once in its log (`nameOnce`). A list
 * whose items each stand alone reads without the items that are not of its type (`storedItems`), so such an item costs
 * itself, never the items beside it. A column that stores one JSON value reads through `storedValue` the same way.
 */

/** The JSON type of a stored list's items, as SQLite's `json_each` names it in its `type` column. */
export type StoredItem = "text" | "object";

/** Whether a parsed item is of each `StoredItem` type: a string, or a plain object. */
const IS_ITEM: Record<StoredItem, (item: unknown) => boolean> = {
  text: item => typeof item === "string",
  object: item => typeof item === "object" && item !== null && !Array.isArray(item),
};

/** Whether `value`, one parsed item of a stored list, is of JSON type `item`, as `storedList` tests each item. */
export function isStoredItem(value: unknown, item: StoredItem): boolean {
  return IS_ITEM[item](value);
}

/** What a list of each `StoredItem` type holds, in the words a log line or a failure uses. */
export const ITEMS: Record<StoredItem, string> = { text: "strings", object: "objects" };

/**
 * Why a stored text holds no JSON value, in a fixed form: the parser's message quotes the text around where it stopped,
 * and a line naming the row goes to `daemon.log`, `rerail support-bundle`'s output and `rerail scrub`'s own line, so it
 * would copy a secret stored beside the damage into each of them.
 */
const NO_JSON = "it is no JSON";

/**
 * The JSON value `text` holds, or why it holds none, for a column whose stored JSON is one value rather than a list (a
 * checkout's scan settings): the value comes wrapped, since a JSON string is a string too.
 */
export function storedValue(text: string): { value: unknown } | string {
  try {
    return { value: JSON.parse(text) };
  } catch {
    return NO_JSON;
  }
}

/** The JSON array `text` holds, or why it holds none. */
export function storedArray(text: string): unknown[] | string {
  const stored = storedValue(text);
  if (typeof stored === "string") return stored;
  return Array.isArray(stored.value) ? stored.value : "it parses to another JSON value";
}

/** The JSON array of `item`s `text` holds, or why it holds none. */
export function storedList(text: string, item: StoredItem): unknown[] | string {
  const value = storedArray(text);
  if (typeof value === "string") return value;
  return value.every(entry => isStoredItem(entry, item)) ? value : "an item of it is another JSON value";
}

/**
 * The `item`s of the JSON array `text` holds and how many of its items are not, which the reader leaves out, or why
 * `text` holds no array. An audit's lists read whole or as none (`storedList`), since its record says which it lost.
 */
export function storedItems(text: string, item: StoredItem): { items: unknown[]; left: number } | string {
  const value = storedArray(text);
  if (typeof value === "string") return value;
  const items = value.filter(entry => isStoredItem(entry, item));
  return { items, left: value.length - items.length };
}

/** Where a reader writes the line that names a row whose stored text does not read. */
export type StoredListLog = Pick<NodeJS.WriteStream, "write">;

/**
 * Each place this process has named in a log, by its database file and place, so a page read again, or the same text
 * read through another connection, writes no line again.
 */
const NAMED = new Set<string>();

/** Writes `line` to `log` the first time this process meets `place` in the database `file`, and never again. */
export function nameOnce(log: StoredListLog, { file, place }: { file: string; place: string }, line: string): void {
  const key = `${file}\0${place}`;
  if (NAMED.has(key)) return;
  NAMED.add(key);
  log.write(line);
}
