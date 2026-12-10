/**
 * The daemon serves this page, so every request is same-origin and relative, and carries the daemon's access
 * capability as `x-rerail-access`, from this origin's storage. The link that opened the page carries a one-time code
 * instead (index.html takes it from the address); the page exchanges it for the capability before its first request
 * (`adoptAccessCode`). After the daemon restarts, a browser it remembers gets the new capability on the first `401`
 * (`admitted`). A custom header cannot cross origins without a preflight the daemon never grants, so no other site can
 * send it. A conditional GET that answers 304 reports no body; the caller keeps what it has.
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

/*
 * This browser's key, so it stays connected across daemon starts (threat-model.md B1, Remembered browsers). When a
 * link the daemon opened itself connects the browser, the page makes an ECDSA P-256 key pair whose private half
 * WebCrypto keeps from scripts (the browser still saves it in its profile), gives the daemon the public half with the
 * code, and keeps the private half in this origin's IndexedDB under the id the daemon gave it, and that id in
 * localStorage. After a restart, the page signs the daemon's challenge with it and gets the new capability
 * (`admitted`). Clearing this site's data forgets it.
 */

/** Where this origin's storage keeps the id the daemon knows this browser's key by. */
const BROWSER_KEY_ID = "rerail-browser-key";

const KEY_DATABASE = "rerail";
const KEY_STORE = "keys";

function openKeyDatabase() {
  return new Promise((resolve, reject) => {
    const request = indexedDB.open(KEY_DATABASE, 1);
    request.onupgradeneeded = () => request.result.createObjectStore(KEY_STORE);
    request.onsuccess = () => resolve(request.result);
    request.onerror = () => reject(request.error);
  });
}

/** Runs `act` on the key store in one transaction of `mode`, and answers what its last request read once that commits. */
async function inKeyStore(mode, act) {
  const database = await openKeyDatabase();
  try {
    return await new Promise((resolve, reject) => {
      const transaction = database.transaction(KEY_STORE, mode);
      const request = act(transaction.objectStore(KEY_STORE));
      transaction.oncomplete = () => resolve(request?.result);
      transaction.onerror = () => reject(transaction.error);
      transaction.onabort = () => reject(transaction.error);
    });
  } finally {
    database.close();
  }
}

/**
 * A new key pair for this browser: the public half as the JWK the daemon takes, and `keep(id, replaces)`, which keeps
 * the private half under `id` once the daemon remembered it, names it this browser's key, and drops the one it
 * replaces. Rejects where WebCrypto or IndexedDB is missing.
 */
async function newBrowserKey() {
  const pair = await crypto.subtle.generateKey({ name: "ECDSA", namedCurve: "P-256" }, false, ["sign", "verify"]);
  const { kty, crv, x, y } = await crypto.subtle.exportKey("jwk", pair.publicKey);
  return {
    publicKey: { kty, crv, x, y },
    keep: async (id, replaces) => {
      await inKeyStore("readwrite", store => store.put(pair.privateKey, id));
      localStorage.setItem(BROWSER_KEY_ID, id);
      if (replaces !== null && replaces !== id) await inKeyStore("readwrite", store => store.delete(replaces)).catch(() => undefined);
    },
  };
}

/** Whether this browser keeps a key the daemon gave an id. */
function hasBrowserKey() {
  try {
    return localStorage.getItem(BROWSER_KEY_ID) !== null;
  } catch {
    return false;
  }
}

/**
 * `challenge` signed with this browser's key, as the daemon takes it (`{ key, challenge, signature }`); null when the
 * key its id names is gone.
 */
async function signedChallenge(key, challenge) {
  const privateKey = await inKeyStore("readonly", store => store.get(key));
  if (!(privateKey instanceof CryptoKey)) return null;
  const signature = new Uint8Array(await crypto.subtle.sign({ name: "ECDSA", hash: "SHA-256" }, privateKey, new TextEncoder().encode(challenge)));
  let text = "";
  for (const byte of signature) text += String.fromCharCode(byte);
  return { key, challenge, signature: btoa(text).replaceAll("+", "-").replaceAll("/", "_").replace(/=+$/u, "") };
}

/**
 * Forgets the key `key` names, which the daemon no longer remembers, and the id of it, unless another tab has made
 * another key this browser's meanwhile.
 */
async function forgetBrowserKey(key) {
  if (localStorage.getItem(BROWSER_KEY_ID) === key) localStorage.removeItem(BROWSER_KEY_ID);
  await inKeyStore("readwrite", store => store.delete(key)).catch(() => undefined);
}

/**
 * Exchanges `code`, the one-time code of the link that opened the page, for the daemon's capability, and keeps that in
 * this origin's storage; whether it did. Only the daemon's answer is stored: a code it refuses (used already, expired,
 * or never issued, as a link another site sent the browser to carries) leaves the capability this browser holds in
 * place, so it keeps working. With it the page gives the public half of a new key for this browser, in place of the
 * one it kept; a daemon that opened the link itself remembers it, so its next start lets this browser in without a
 * link. A link a command printed connects the browser until the daemon stops, and the daemon names no key for it.
 */
export async function adoptAccessCode(code) {
  if (typeof code !== "string" || code === "") return false;
  try {
    const key = await newBrowserKey().catch(() => null);
    const replaces = localStorage.getItem(BROWSER_KEY_ID);
    const response = await fetch(new URL(ACCESS_EXCHANGE_PATH, location.origin), {
      method: "POST",
      headers: { "x-rerail-access-code": code, ...(key === null ? {} : { "content-type": "application/json" }) },
      ...(key === null ? {} : { body: JSON.stringify({ publicKey: key.publicKey, ...(replaces === null ? {} : { replaces }) }) }),
    });
    if (!response.ok) return false;
    const body = await response.json();
    if (typeof body?.accessToken !== "string" || body.accessToken === "") return false;
    localStorage.setItem(ACCESS_KEY, body.accessToken);
    if (key !== null && typeof body.browserKey === "string") await key.keep(body.browserKey, replaces).catch(() => undefined);
    return true;
  } catch {
    return false;
  }
}

/** Where a remembered browser asks for a challenge, and sends it back signed for the capability. */
const ACCESS_CHALLENGE_PATH = "/access/challenge";
const ACCESS_RESUME_PATH = "/access/resume";

/**
 * Gets the capability of the daemon now running for a browser it remembers, and keeps it in this
 * origin's storage; whether it did. A daemon that no longer remembers the key (forgotten, or one of another home) has
 * the page forget it too, so it asks again only once a link connects it.
 */
async function resumeAccess() {
  if (!hasBrowserKey()) return false;
  try {
    const key = localStorage.getItem(BROWSER_KEY_ID);
    const asked = await fetch(new URL(ACCESS_CHALLENGE_PATH, location.origin), { method: "POST" });
    if (!asked.ok) return false;
    const { challenge } = await asked.json();
    if (typeof challenge !== "string") return false;
    const signed = await signedChallenge(key, challenge);
    // An id whose key this browser lost (its storage partly cleared) can never sign: drop it, and ask for a link.
    if (signed === null) {
      await forgetBrowserKey(key);
      return false;
    }
    const response = await fetch(new URL(ACCESS_RESUME_PATH, location.origin), {
      method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify(signed),
    });
    const body = await response.json().catch(() => null);
    if (body?.error === "browser-key-refused") await forgetBrowserKey(key);
    if (!response.ok || typeof body?.accessToken !== "string" || body.accessToken === "") return false;
    localStorage.setItem(ACCESS_KEY, body.accessToken);
    return true;
  } catch {
    return false;
  }
}

/** The resume in flight, shared by every request a `401` met meanwhile; undefined when none is. */
let resuming;

/**
 * `request()`'s answer; when it is a `401` and this browser got the running daemon's capability with its key, the
 * answer to `request()` sent again, which reads the stored capability anew.
 */
async function admitted(request) {
  const response = await request();
  if (response.status !== 401) return response;
  resuming ??= resumeAccess().finally(() => {
    resuming = undefined;
  });
  return await resuming ? await request() : response;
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
  const response = await admitted(() => fetch(apiUrl(path), {
    headers: { ...accessHeaders(), ...(etag === undefined ? {} : { "if-none-match": etag }) },
  }));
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
  const response = await admitted(() => fetch(apiUrl(path), { headers: accessHeaders(), signal }));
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
 * from being made (`503 database-busy`) throws a `DatabaseBusy` Error in the daemon's words, which say why and when to
 * try again.
 */
function writeRefused(method, path, status, text) {
  let body = null;
  try {
    body = JSON.parse(text);
  } catch {}
  if (body?.error === "not-on-disk" && typeof body.message === "string") return Object.assign(new Error(body.message), { name: "NotOnDisk" });
  if (body?.error === "database-busy" && typeof body.message === "string") return Object.assign(new Error(body.message), { name: "DatabaseBusy" });
  const code = typeof body?.error === "string" ? body.error : null;
  const apiMessage = typeof body?.message === "string" && body.message.trim() !== "" ? body.message : null;
  return Object.assign(new Error(`${method} ${path} answered ${status}: ${text.slice(0, 200)}`), { status, code, apiMessage });
}

/**
 * Whether a write's error is a change the daemon made but could not confirm on the disk (`writeRefused`'s
 * `NotOnDisk`): the page keeps what it shows of the change and sends the writes after it.
 */
export const madeButUnconfirmed = error => error?.name === "NotOnDisk";

/**
 * What a write throws when it never reached the daemon (fetch's own failure, no answer at all): an `Unreachable` Error
 * with fetch's words, so a toast can tell it from a bug in the page, which throws the same TypeError.
 */
const unreachable = error => Object.assign(new Error(error?.message ?? String(error), { cause: error }), { name: "Unreachable" });

/** `signal`, when given, aborts the request: `send` then rejects with the signal's reason. */
export async function send(method, path, body, { signal } = {}) {
  if (accessAdopting !== undefined) await accessAdopting;
  // A 401 changed nothing, so the write goes again once this browser has the running daemon's capability.
  const response = await admitted(() => fetch(apiUrl(path), {
    method,
    headers: { ...accessHeaders(), "content-type": "application/json" },
    body: JSON.stringify(body),
    signal,
  }).catch(error => {
    throw signal?.aborted ? error : unreachable(error);
  }));
  const etag = response.headers.get("etag") ?? undefined;
  const text = await response.text();
  if (response.status === 401) throw accessRequired();
  if (!response.ok) throw writeRefused(method, path, response.status, text);
  return { status: response.status, etag, body: text === "" ? undefined : JSON.parse(text) };
}
