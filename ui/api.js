/**
 * The daemon serves this page, so every request is same-origin and relative, and carries the daemon's access
 * capability as `x-rerail-access`, from this origin's storage. The link that opened the page carries a one-time code
 * instead (index.html takes it from the address); the page exchanges it for the capability before its first request
 * (`adoptAccessCode`). A custom header cannot cross origins without a preflight the daemon never grants, so no other
 * site can send it. A conditional GET that answers 304 reports no body; the caller keeps what it has.
 */

/** What a request without the capability is told: the page has to be opened from a fresh link. */
export const ACCESS_HINT = "Open the dashboard with rerail manage: this browser has no access link to the daemon now running.";

/** Where this origin's storage keeps the capability. */
export const ACCESS_KEY = "rerail-access";

/** Where the page exchanges its link's one-time code for the capability, sent in `x-rerail-access-code`. */
const ACCESS_EXCHANGE_PATH = "/access/token";

/** A `401`: the daemon is up and this browser lacks its capability, which is not a lost connection. */
function accessRequired() {
  return Object.assign(new Error(ACCESS_HINT), { name: "AccessRequired" });
}

/** Resolve `path` against this page and refuse anything that leaves the daemon's `/api/` surface or `/healthz`. */
function apiUrl(path) {
  const url = new URL(path, location.origin);
  if (url.origin !== location.origin || !(url.pathname.startsWith("/api/") || url.pathname === "/healthz")) throw new Error(`refusing request outside /api/: ${path}`);
  return url;
}

/**
 * Exchanges `code`, the one-time code of the link that opened the page, for the daemon's capability, and keeps that in
 * this origin's storage; whether it did. Only the daemon's answer is stored: a code it refuses (used already, expired,
 * or never issued, as a link another site sent the browser to carries) leaves the capability this browser holds in
 * place, so it keeps working.
 */
export async function adoptAccessCode(code) {
  if (typeof code !== "string" || code === "") return false;
  try {
    const response = await fetch(new URL(ACCESS_EXCHANGE_PATH, location.origin), { method: "POST", headers: { "x-rerail-access-code": code } });
    if (!response.ok) return false;
    const body = await response.json();
    if (typeof body?.accessToken !== "string" || body.accessToken === "") return false;
    localStorage.setItem(ACCESS_KEY, body.accessToken);
    return true;
  } catch {
    return false;
  }
}

/**
 * The exchange of the code index.html took from the address, while it is in flight; undefined once it settled, or when
 * the page opened without one. A request waits for it before it reads the stored capability; with none pending, a
 * request calls `fetch` before its first await, so requests go out in the order they were made.
 */
let accessAdopting = (() => {
  const code = globalThis.rerailAccessCode;
  delete globalThis.rerailAccessCode;
  if (typeof code !== "string" || code === "") return undefined;
  return adoptAccessCode(code).finally(() => {
    accessAdopting = undefined;
  });
})();

function accessHeaders() {
  let access = null;
  try {
    access = localStorage.getItem(ACCESS_KEY);
  } catch {}
  return access === null ? {} : { "x-rerail-access": access };
}

/**
 * The API's error `code` and its own `apiMessage`, the reason for a person, in a refusal's body (`{ error, message }`);
 * each `null` when the body holds none.
 */
async function refusal(response) {
  try {
    const body = await response.json();
    return {
      code: typeof body?.error === "string" ? body.error : null,
      apiMessage: typeof body?.message === "string" && body.message.trim() !== "" ? body.message : null,
    };
  } catch {
    return { code: null, apiMessage: null };
  }
}

/**
 * What a read that did not answer OK throws: the 401's `AccessRequired`, else an Error carrying the answer's `status`,
 * and the API's error `code` and `apiMessage` (each `null` without one), its `message` "<path> answered <status>".
 */
async function refused(path, response) {
  if (response.status === 401) return accessRequired();
  return Object.assign(new Error(`${path} answered ${response.status}`), { status: response.status, ...await refusal(response) });
}

/** A failed read throws as `refused` says; callers match its `message`. */
export async function get(path, { etag } = {}) {
  if (accessAdopting !== undefined) await accessAdopting;
  const response = await fetch(apiUrl(path), {
    headers: { ...accessHeaders(), ...(etag === undefined ? {} : { "if-none-match": etag }) },
  });
  const nextEtag = response.headers.get("etag") ?? undefined;
  if (response.status === 304) return { status: 304, etag: nextEtag, body: undefined };
  if (!response.ok) throw await refused(path, response);
  return { status: response.status, etag: nextEtag, body: await response.json() };
}

/** One server-sent event's lines, up to the blank line that ends it, as `{ event, data }`; `event` "message" by default. */
export function parseMessage(text) {
  let event = "message";
  const data = [];
  for (const line of text.split("\n")) {
    if (line.startsWith("event: ")) event = line.slice("event: ".length);
    else if (line.startsWith("data: ")) data.push(line.slice("data: ".length));
  }
  return { event, data: data.join("\n") };
}

/** Hands on each whole message in `text`, in order; returns the start of a message not whole yet. */
function deliver(text, onMessage) {
  let rest = text;
  for (let end = rest.indexOf("\n\n"); end !== -1; end = rest.indexOf("\n\n")) {
    onMessage(parseMessage(rest.slice(0, end)));
    rest = rest.slice(end + 2);
  }
  return rest;
}

/**
 * Follow a stream of server-sent events the daemon holds open (its change stream, `GET /api/changes`), through
 * `fetch` because `EventSource` cannot send the access header; `onMessage` gets each message as it arrives. Resolves
 * when the daemon ends it, rejects when it was refused (as `get` rejects) or broke, when `onMessage` throws, or once
 * `signal` ends it here. However it ends, the stream is let go of, so its connection closes.
 */
export async function follow(path, onMessage, signal) {
  if (accessAdopting !== undefined) await accessAdopting;
  const response = await fetch(apiUrl(path), { headers: accessHeaders(), signal });
  if (!response.ok) throw await refused(path, response);
  const reader = response.body.pipeThrough(new TextDecoderStream()).getReader();
  let rest = "";
  try {
    for (;;) {
      const { value, done } = await reader.read();
      if (done) return;
      rest = deliver(rest + value, onMessage);
    }
  } finally {
    reader.cancel().catch(() => {});
  }
}

/**
 * What a write that did not answer OK throws: an Error "<method> <path> answered <status>: <body>", or for a change the
 * daemon made but could not confirm on the disk (`503 not-on-disk`), a `NotOnDisk` Error in the daemon's own words,
 * which say the change was made: the page must not tell a person it failed. A change another process's write lock kept
 * from being made (`503 database-busy`) throws an Error in the daemon's words, which say why and when to try again.
 */
function writeRefused(method, path, status, text) {
  let body = null;
  try {
    body = JSON.parse(text);
  } catch {}
  if (body?.error === "not-on-disk" && typeof body.message === "string") return Object.assign(new Error(body.message), { name: "NotOnDisk" });
  if (body?.error === "database-busy" && typeof body.message === "string") return new Error(body.message);
  return new Error(`${method} ${path} answered ${status}: ${text.slice(0, 200)}`);
}

/**
 * Whether a write's error is a change the daemon made but could not confirm on the disk (`writeRefused`'s
 * `NotOnDisk`): the page keeps what it shows of the change and sends the writes after it.
 */
export const madeButUnconfirmed = error => error?.name === "NotOnDisk";

/** `signal`, when given, aborts the request: `send` then rejects with the signal's reason. */
export async function send(method, path, body, { signal } = {}) {
  if (accessAdopting !== undefined) await accessAdopting;
  const response = await fetch(apiUrl(path), {
    method,
    headers: { ...accessHeaders(), "content-type": "application/json" },
    body: JSON.stringify(body),
    signal,
  });
  const etag = response.headers.get("etag") ?? undefined;
  const text = await response.text();
  if (response.status === 401) throw accessRequired();
  if (!response.ok) throw writeRefused(method, path, response.status, text);
  return { status: response.status, etag, body: text === "" ? undefined : JSON.parse(text) };
}
