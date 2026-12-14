/**
 * The page's routes, as pure functions of the URL (the shell applies them; `test/ui/ui-routes.test.ts` covers them).
 *
 * The query names the repository the page shows (`?repository=<key>&checkout=<path>`) and the selected session
 * (`sessionId=<id>`, with the `host` it ran in); every route keeps that scope. The hash names the view: `#overview`
 * (the default), `#pack/<packId>`, `#language/<id>` (every rule for one language), `#created` (Custom rules), `#search` (Search rules),
 * `#packs` (the catalog), `#packs?review=1` (the review before starting), `#create`, `#history` (`?rule=<id>` narrows it to one rule, `?outcome=logged|steered|declined` sets
 * its chip, `?attribution=unattributed` lists only the rule's violations no agent claimed), `#sessions`
 * (`?filter=violations|declined` sets its chip; an old `in-progress` opens All), `#settings`
 * (`?section=about` scrolls to About Rerail),
 * `#merge` (Merge Assist; `?conflict=<id>` brings that conflict into view, as the session's line links it), and
 * `#rule/<id>`: a rule's sheet over the current view (the coding agent's steer links here). Links from steers, the CLI
 * and the status line written before v8 keep working: `#rules` is Overview, `#activity` History, `#rule-packs` the
 * catalog and `#rule-packs?review=1` the review.
 */
import { shownLanguage } from "./models/languages.js";

/**
 * @typedef {"overview" | "pack" | "language" | "created" | "search" | "packs" | "review" | "create" | "history" | "sessions" | "settings" | "merge"} ViewName
 * @typedef {"all" | "logged" | "steered" | "declined"} Outcome   History by rule's chips: All, Log only, Steered, Declined.
 * @typedef {"all" | "corr" | "declined"} SessionFilter History by session's chips: All, With violations, Declined steers.
 * @typedef {object} Route
 * @property {ViewName | null} view  `null` for a rule link: the sheet opens over whatever view shows.
 * @property {string} [pack]         The pack a `pack` route shows.
 * @property {string} [language]     The language a `language` route shows (`models/languages.js` names them).
 * @property {string} [filterRule]   The rule History is narrowed to.
 * @property {Outcome} [outcome]     History by rule's chip (`history` routes only).
 * @property {"unattributed"} [attribution] History lists only the rule's unattributed violations (`history` routes only).
 * @property {SessionFilter} [sessionFilter] History by session's chip (`sessions` routes only).
 * @property {string} [rule]         The rule whose sheet is open.
 * @property {string} [session]      The session Sessions selects.
 * @property {boolean} [jump]        Sessions scrolls to the selected session's first violation.
 * @property {string} [conflict]     The conflict Merge Assist shows (`merge` routes only).
 * @property {"about"} [section]     The section Settings scrolls to (`settings` routes only).
 */

/** Hashes that name a view by themselves, the legacy ones included. */
const PLAIN = {
  overview: "overview", rules: "overview",
  created: "created", search: "search", create: "create", sessions: "sessions", settings: "settings", merge: "merge",
  packs: "packs", "rule-packs": "packs",
  history: "history", activity: "history",
};

const decode = text => {
  try { return decodeURIComponent(text); } catch { return ""; }
};
/** Ids keep `:` readable in the address bar (`typescript:no-any`), as steer links write them. */
const encode = id => encodeURIComponent(id).replace(/%3A/gi, ":");

/** History by rule's chips as the hash spells them; All has no parameter. */
const OUTCOMES = { logged: true, steered: true, declined: true };
/** History by session's chips: the hash's word for each, and back. */
const SESSION_FILTER_PARAM = { corr: "violations", declined: "declined" };
const SESSION_FILTER = { violations: "corr", declined: "declined" };
/** `table[key]` for a key the table itself holds; a URL's text never reaches inherited names like "constructor". */
const own = (table, key) => (typeof key === "string" && Object.hasOwn(table, key) ? table[key] : undefined);

/** Routes whose link ends in an id (`#rule/<id>`, `#pack/<id>`, `#language/<id>`): the rest of the hash is the id, `?` included. */
const ID_ROUTES = [
  ["rule/", rule => (rule === "" ? { view: null } : { view: null, rule })],
  ["pack/", pack => (pack === "" ? { view: "overview" } : { view: "pack", pack })],
  // A language shown with another has no page of its own: a typed or shared `#language/typescript` opens JavaScript and TypeScript's.
  ["language/", language => (language === "" ? { view: "overview" } : { view: "language", language: shownLanguage(language) })],
];

/** What each view reads from its query, merged over `{ view }`; a view missing here reads nothing. */
const QUERY_READERS = {
  packs: params => (params.get("review") === "1" ? { view: "review" } : {}),
  history: params => {
    const filterRule = params.get("rule"), outcome = params.get("outcome");
    return {
      ...(filterRule ? { filterRule } : {}), ...(own(OUTCOMES, outcome) ? { outcome } : {}),
      ...(params.get("attribution") === "unattributed" ? { attribution: "unattributed" } : {}),
    };
  },
  sessions: params => {
    const sessionFilter = own(SESSION_FILTER, params.get("filter"));
    return sessionFilter ? { sessionFilter } : {};
  },
  merge: params => {
    const conflict = params.get("conflict");
    return conflict ? { conflict } : {};
  },
  settings: params => (params.get("section") === "about" ? { section: "about" } : {}),
};

/** `[path, params]` of a hash without its `#`. */
function splitQuery(raw) {
  const at = raw.indexOf("?");
  return at < 0 ? [raw, new URLSearchParams()] : [raw.slice(0, at), new URLSearchParams(raw.slice(at + 1))];
}

/** The route a hash (with or without its `#`) names; anything unknown is Overview. */
export function parseRoute(hash) {
  const raw = hash.startsWith("#") ? hash.slice(1) : hash;
  const idRoute = ID_ROUTES.find(([prefix]) => raw.startsWith(prefix));
  if (idRoute) return idRoute[1](decode(raw.slice(idRoute[0].length)));
  const [path, params] = splitQuery(raw);
  const view = PLAIN[path] ?? "overview";
  const read = own(QUERY_READERS, view);
  return { view, ...(read ? read(params) : {}) };
}

/** `key=value` pairs (values encoded as ids are), joined into a hash's query; "" without any. */
function query(pairs) {
  const text = pairs.filter(([, v]) => v !== undefined).map(([k, v]) => `${k}=${encode(v)}`).join("&");
  return text === "" ? "" : `?${text}`;
}

/** The hash (without `#`) the page writes for `route`: the open rule's link while its sheet shows, else the view's. */
export function hashOf(route) {
  if (route.rule) return `rule/${encode(route.rule)}`;
  switch (route.view) {
    case "pack": return `pack/${encode(route.pack ?? "")}`;
    case "language": return `language/${encode(route.language ?? "")}`;
    case "review": return "packs?review=1";
    case "history": return `history${query([
      ["outcome", own(OUTCOMES, route.outcome) ? route.outcome : undefined], ["rule", route.filterRule || undefined],
      ["attribution", route.attribution === "unattributed" ? "unattributed" : undefined],
    ])}`;
    case "sessions": return `sessions${query([["filter", own(SESSION_FILTER_PARAM, route.sessionFilter)]])}`;
    case "merge": return `merge${query([["conflict", route.conflict || undefined]])}`;
    default: return route.view ?? "overview";
  }
}

/**
 * The route a fresh page opens on. A session link (`?sessionId=<id>`) opens Sessions on that session whatever the
 * hash says, a rule link's sheet over it included; a rule link alone opens over Overview.
 */
export function bootRoute(search, hash) {
  const route = parseRoute(hash);
  const session = new URLSearchParams(search).get("sessionId");
  if (session) return route.rule === undefined ? { view: "sessions", session } : { view: "sessions", session, rule: route.rule };
  return route.view === null ? { ...route, view: "overview" } : route;
}

/**
 * The page's URL showing `route`, from the current `href`: the repository and checkout stay as they are; `sessionId`
 * is set to `session`, or dropped with `null`, and the `host` that came with a session link goes once another
 * session (or none) is shown.
 */
export function urlFor(href, route, session = null) {
  const url = new URL(href);
  if (url.searchParams.get("sessionId") !== session) url.searchParams.delete("host");
  if (session) url.searchParams.set("sessionId", session); else url.searchParams.delete("sessionId");
  url.hash = hashOf(route);
  return url.href;
}

/** `href` without the page's scope and session, on Overview. */
function overviewUrl(href) {
  const url = new URL(href);
  for (const name of ["repository", "checkout", "sessionId", "host"]) url.searchParams.delete(name);
  url.hash = hashOf({ view: "overview" });
  return url;
}

/** The URL showing repository `key`'s Overview, or with `null` the page that asks for a repository. */
export function repositoryUrl(href, key) {
  const url = overviewUrl(href);
  if (key !== null) url.searchParams.set("repository", key);
  return url.href;
}

/** The URL showing the Overview of repository `key` scoped to its checkout at `checkoutPath`. */
export function checkoutUrl(href, key, checkoutPath) {
  const url = overviewUrl(href);
  url.searchParams.set("repository", key);
  url.searchParams.set("checkout", checkoutPath);
  return url.href;
}
