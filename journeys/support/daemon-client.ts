/**
 * The installed daemon, as a person's own tools reach it: its address and access token from `<rerailHome>/daemon.json`,
 * which the daemon writes when it starts and removes when it stops, and the token sent in the header the dashboard
 * page sends. Read again on every request, so a daemon that restarted is followed.
 */
import { readFileSync } from "node:fs";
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
  const send = async <T>(method: string, path: string, query: Record<string, string>, body?: unknown): Promise<T> => {
    const state = readDaemonFile(sandbox);
    const url = requestUrl(state, path, query);
    const access: Record<string, string> = state.accessToken === undefined ? {} : { [ACCESS_HEADER]: state.accessToken };
    const response = await fetch(url, body === undefined
      ? { method, headers: access }
      : { method, headers: { ...access, "content-type": "application/json" }, body: JSON.stringify(body) });
    const text = await response.text();
    if (!response.ok) throw new Error(`${method} ${url.pathname}${url.search} answered ${response.status}: ${text}`);
    return JSON.parse(text) as T;
  };
  return {
    get: (path, query = {}) => send("GET", path, query),
    post: (path, body) => send("POST", path, {}, body),
  };
}
