/**
 * The installed daemon, as a person's own tools reach it: its address and access token from `<rerailHome>/daemon.json`,
 * which the daemon writes when it starts and removes when it stops, and the token sent in the header the dashboard
 * page sends. Read again on every request, so a daemon that restarted is followed.
 */
import { readFileSync, realpathSync } from "node:fs";
import { join } from "node:path";
import { DAEMON_STATE_FILE } from "../../src/runtime/index.js";
import type { Sandbox } from "./sandbox.js";

/**
 * The header and the link's query parameter that carry the access token. `src/runtime/daemon-control.ts`
 * (`DAEMON_ACCESS_HEADER`, `DAEMON_ACCESS_PARAM`) defines them; the runtime's index does not export them, so they are
 * written here as the product spells them.
 */
const ACCESS_HEADER = "x-rerail-access";
const ACCESS_PARAM = "rerail-access";

/** What a journey reads from `daemon.json`: the fields every daemon of a published version writes. */
export interface DaemonFile {
  url: string;
  accessToken?: string;
  port: number;
  version: string;
  packageRoot: string;
  ui: string;
  [field: string]: unknown;
}

export function readDaemonFile(sandbox: Pick<Sandbox, "rerailHome">): DaemonFile {
  return JSON.parse(readFileSync(join(sandbox.rerailHome, DAEMON_STATE_FILE), "utf8")) as DaemonFile;
}

/**
 * `page` (the daemon's root by default) as the link `rerail manage` gives a person, in the form `dashboardLink`
 * (`src/runtime/daemon-control.ts`) builds: on the origin a browser on this machine reaches (an unspecified bind
 * address is loopback), with the access token in `rerail-access`, which the page keeps and then sends as a header.
 */
export function accessLink(state: Pick<DaemonFile, "url" | "accessToken">, page: string = state.url): string {
  const reachable = (url: string): URL => {
    const parsed = new URL(url);
    if (parsed.hostname === "0.0.0.0" || parsed.hostname === "[::]") parsed.hostname = "127.0.0.1";
    return parsed;
  };
  const link = reachable(page);
  if (state.accessToken === undefined || link.origin !== reachable(state.url).origin) return page;
  link.searchParams.set(ACCESS_PARAM, state.accessToken);
  return link.href;
}

export interface DaemonClient {
  get<T>(path: string, query?: Record<string, string>): Promise<T>;
  post<T>(path: string, body: unknown): Promise<T>;
  put<T>(path: string, body: unknown): Promise<T>;
  delete<T>(path: string, query?: Record<string, string>): Promise<T>;
  /** Any request, answered whatever its status: for a journey that asserts a refusal (`404 rule-not-found`). */
  request(method: string, path: string, options?: { query?: Record<string, string>; body?: unknown }): Promise<{ status: number; body: unknown }>;
}

/** `path` with `query` on the daemon `state` records, which must serve http: one over https pins its own certificate. */
function requestUrl(state: DaemonFile, path: string, query: Record<string, string>): URL {
  if (new URL(state.url).protocol !== "http:") throw new Error(`the journeys reach an http daemon, and daemon.json names ${state.url}`);
  const url = new URL(path, state.url);
  for (const [name, value] of Object.entries(query)) url.searchParams.set(name, value);
  return url;
}

/** Requests to the sandbox's daemon as a person makes them; a status other than 2xx throws with the daemon's answer. */
export function daemonClient(sandbox: Pick<Sandbox, "rerailHome">): DaemonClient {
  const answer = async (method: string, path: string, query: Record<string, string>, body?: unknown): Promise<{ status: number; ok: boolean; url: URL; text: string }> => {
    const state = readDaemonFile(sandbox);
    const url = requestUrl(state, path, query);
    const access: Record<string, string> = state.accessToken === undefined ? {} : { [ACCESS_HEADER]: state.accessToken };
    const response = await fetch(url, body === undefined
      ? { method, headers: access }
      : { method, headers: { ...access, "content-type": "application/json" }, body: JSON.stringify(body) });
    return { status: response.status, ok: response.ok, url, text: await response.text() };
  };
  const send = async <T>(method: string, path: string, query: Record<string, string>, body?: unknown): Promise<T> => {
    const { ok, status, url, text } = await answer(method, path, query, body);
    if (!ok) throw new Error(`${method} ${url.pathname}${url.search} answered ${status}: ${text}`);
    return JSON.parse(text) as T;
  };
  return {
    get: (path, query = {}) => send("GET", path, query),
    post: (path, body) => send("POST", path, {}, body),
    put: (path, body) => send("PUT", path, {}, body),
    delete: (path, query = {}) => send("DELETE", path, query),
    request: async (method, path, options = {}) => {
      const { status, text } = await answer(method, path, options.query ?? {}, options.body);
      return { status, body: text === "" ? undefined : (JSON.parse(text) as unknown) };
    },
  };
}

/**
 * Fields removed from {@link apiSnapshot}, by the route they come from, at any depth of that route's answer. Each is a
 * value that moves when nothing a person keeps has changed: the moment a pack list was read, a session's newest event
 * or a rule's last sighting (they move whenever one more session runs), and the cursor of a page. Every other field is
 * kept, a version too: an update that legitimately changes one is asserted by the journey.
 */
const VOLATILE_FIELDS: Readonly<Record<string, ReadonlySet<string>>> = {
  // When npm was last asked for the list of packs (`readAt`).
  "/api/rule-packs": new Set(["readAt"]),
  // A session's newest event moves with each hook the session sends (`lastEventAt`); the next page's position.
  "/api/sessions": new Set(["lastEventAt", "nextCursor"]),
  // A rule's last sighting moves when a session sees it again (`lastSeenAt`).
  "/api/rules/activity": new Set(["lastSeenAt"]),
  "/api/violations": new Set(["nextCursor"]),
};

/** `value` without the `drop` fields, at any depth. */
function withoutFields(value: unknown, drop: ReadonlySet<string>): unknown {
  if (Array.isArray(value)) return value.map((inner) => withoutFields(inner, drop));
  if (value !== null && typeof value === "object") {
    return Object.fromEntries(Object.entries(value).filter(([name]) => !drop.has(name)).map(([name, inner]) => [name, withoutFields(inner, drop)]));
  }
  return value;
}

/**
 * What the dashboard reads of the repository's rules, the library, the packs, the sessions, the violations and the
 * rules' activity, as the daemon answers now, with the {@link VOLATILE_FIELDS} removed. Two snapshots of the same state are
 * equal, so a journey can compare one taken before an update with one taken after it.
 */
export async function apiSnapshot(sandbox: Pick<Sandbox, "rerailHome" | "repo">): Promise<Record<string, unknown>> {
  const api = daemonClient(sandbox);
  const { repositories } = await api.get<{ repositories: Array<{ repositoryKey: string }> }>("/api/repositories");
  if (repositories.length !== 1) throw new Error(`expected the one repository set-up started, the daemon lists ${repositories.length}`);
  const repository = repositories[0]!.repositoryKey;
  const checkout = realpathSync(sandbox.repo);
  const all = { since: "0", limit: "200" };
  const reads: Record<string, Promise<unknown>> = {
    "/api/repository/rules": api.get("/api/repository/rules", { repository, checkout }),
    "/api/library-rules": api.get("/api/library-rules"),
    "/api/rule-packs": api.get("/api/rule-packs", { checkout }),
    "/api/sessions": api.get("/api/sessions", { limit: "200" }),
    "/api/violations": api.get("/api/violations", all),
    "/api/rules/activity": api.get("/api/rules/activity", { since: "0" }),
  };
  return Object.fromEntries(await Promise.all(Object.entries(reads).map(async ([path, read]) => [path, withoutFields(await read, VOLATILE_FIELDS[path] ?? new Set())])));
}
