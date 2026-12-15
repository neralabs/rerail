import { createHash, randomBytes } from "node:crypto";
import { zodToOpenAPIRegistry, type ZodOpenAPIMetadata } from "@asteasolutions/zod-to-openapi";
import { createRoute, OpenAPIHono, z } from "@hono/zod-openapi";
import type { Context, MiddlewareHandler } from "hono";
import { bodyLimit } from "hono/body-limit";
import { duplicateJsonKeyError } from "../engine/json-duplicate-keys.js";
import type { RememberedBrowsers } from "./remembered-browsers.js";
import {
  codeRuleAstRelationSchema,
  codeRuleAstRuleSchema,
  codeRuleFormatArgsSchema,
  codeRulePredicateSchema,
  codeRuleOptionConditionSchema,
  codeRuleParseSchema,
  codeRuleQuerySchema,
  codeRuleSchema,
  codeRuleUtilitySchema,
  codeRuleValueSchema,
} from "../engine/code-rule/code-rule-schema.js";
import { semanticSchemaComponents } from "../engine/code-rule/code-rule-schema-semantic.js";

import { conversationRuleSchema, matchConditionSchema, sampleSourceSchema } from "../engine/catalog/rule-schema.js";
import { auditControlsSchema, auditRequestSchema } from "../engine/audit/audit-control-schema.js";
import {
  DAEMON_ACCESS_CHALLENGE_PATH,
  DAEMON_ACCESS_CODE_HEADER,
  DAEMON_ACCESS_EXCHANGE_PATH,
  DAEMON_ACCESS_HEADER,
  DAEMON_ACCESS_RESUME_PATH,
  DASHBOARD_CODE_TTL_MS,
  sameSecret,
} from "../runtime/daemon-control.js";
import { ApiError, invokeOperation, type Operation, type RerailApiStores } from "./operation.js";
import { eventRecordSchema, auditRecordSchema, presentationPreferenceSchema } from "./operations.js";
import { deciderSchema, effectiveRuleSchema, libraryRuleRecordSchema, repositorySummarySchema } from "./repository-contracts.js";
import { checkoutAt, checkoutRuleCatalog, repositoryKeyOf, stoppedCheckoutsDigest } from "./repository-operations.js";
import { budgetStopsVersion } from "../engine/rr/rr-over-budget.js";
import { mountChangeStream } from "./change-stream.js";
import { sessionResponseSchema, sessionSummarySchema } from "./session-contracts.js";

// Named components give the generated client stable type names, and break the recursive
// cycles (ast rules, parsed literals, format arguments, evidence predicates, select_when queries) with a $ref instead of infinite expansion.
// Registered directly rather than via `.openapi()`: zod 4 copies prototype methods onto instances
// at construction, so schemas built before the OpenAPI extension loaded lack that method.
const COMPONENTS: ReadonlyArray<[z.ZodType, string]> = [
  [codeRuleValueSchema, "PolicyValue"],
  [codeRuleAstRuleSchema, "PolicyAstRule"],
  [codeRuleUtilitySchema, "PolicyUtility"],
  [codeRuleOptionConditionSchema, "PolicyOptionCondition"],
  [codeRuleAstRelationSchema, "PolicyAstRelation"],
  ...semanticSchemaComponents(codeRuleParseSchema, codeRuleFormatArgsSchema),
  [codeRulePredicateSchema, "PolicyPredicate"],
  [codeRuleQuerySchema, "PolicyQuery"],
  [codeRuleSchema, "CodeRule"],
  [matchConditionSchema, "MatchCondition"],
  [conversationRuleSchema, "ConversationRule"],
  [effectiveRuleSchema, "EffectiveRule"],
  [deciderSchema, "RuleDecider"],
  [libraryRuleRecordSchema, "LibraryRule"],
  [repositorySummarySchema, "RepositorySummary"],
  [sessionResponseSchema, "SessionResponse"],
  [eventRecordSchema, "EventRecord"],
  [auditRecordSchema, "AuditRecord"],
  [presentationPreferenceSchema, "PresentationPreference"],
  [auditControlsSchema, "AuditControls"],
  [auditRequestSchema, "AuditRequest"],
];
for (const [schema, refId] of COMPONENTS) zodToOpenAPIRegistry.add(schema, { _internal: { refId } });

// Preserve recursive nulls and template patterns that the OpenAPI converter loses.
const valueRegistry = z.registry<{ id: string }>();
valueRegistry.add(codeRuleValueSchema, { id: "PolicyValue" });
const valueSchemas = z.toJSONSchema(valueRegistry, { uri: id => `#/components/schemas/${id}` });
zodToOpenAPIRegistry.add(codeRuleValueSchema, {
  _internal: { refId: "PolicyValue" },
  // The converter's shared metadata type excludes JSON Schema null; this document is OpenAPI 3.1.
  anyOf: valueSchemas.schemas.PolicyValue!.anyOf as NonNullable<ZodOpenAPIMetadata<unknown>["anyOf"]>,
});
zodToOpenAPIRegistry.add(sampleSourceSchema, {
  type: "string",
  pattern: z.toJSONSchema(z.templateLiteral([sampleSourceSchema])).pattern!,
});

const errorSchema = z.object({ error: z.string(), message: z.string() }).openapi("ApiError");
const invalidRequestSchema = z.object({ error: z.literal("invalid-request"), issues: z.array(z.unknown()) }).openapi("InvalidRequest");

const jsonContent = (schema: z.ZodType, description: string) => ({
  description,
  content: { "application/json": { schema } },
});

/**
 * GET operations answered entirely from the database and the rule catalog, so the database's change token and the
 * catalog's digest date them without running the handler. The catalog changes when packs are installed or removed,
 * with or without a database write. Conditional requests are an HTTP concern, so they live here rather than in the
 * shared operation shape that MCP tools also read.
 */
const DATABASE_ETAG_OPERATIONS: ReadonlySet<string> = new Set([
  "repositories_list", "repository_rules_get", "library_rules_list", "library_rules_get", "rerail_rules_list", "user_config_get",
]);

/**
 * GET operations that read audit history. Their tag is a digest of the result, so a result is computed once per
 * change of the database (`historyVersion`) and every poll in between, from any number of dashboard tabs, is answered
 * from it without running the handler.
 */
const RESULT_ETAG_OPERATIONS: ReadonlySet<string> = new Set(["rules_activity", "violations_list", "sessions_list"]);

const ETAG_OPERATIONS: ReadonlySet<string> = new Set([...DATABASE_ETAG_OPERATIONS, ...RESULT_ETAG_OPERATIONS]);

/** Remembered history results; the dashboard asks for a handful of distinct reads per repository and range. */
const REMEMBERED_RESULTS = 64;

interface RememberedResult {
  readonly version: string;
  readonly etag: string;
  readonly result: unknown;
}

/** Key order in a query string must not change the tag; two filters that differ must. */
function normalizedInput(input: Record<string, unknown>): string {
  return JSON.stringify(Object.entries(input).sort(([left], [right]) => (left < right ? -1 : 1)));
}

/** Strong entity-tag over whatever dates the response, scoped to the operation that produced it. */
function entityTag(operationId: string, ...parts: readonly string[]): string {
  const digest = createHash("sha256").update([operationId, ...parts].join("\u0000"));
  return `"${digest.digest("hex").slice(0, 32)}"`;
}

/** `If-None-Match` carries a list; a strong comparison is an exact match against one member. */
function matchesEtag(header: string | undefined, etag: string): boolean {
  if (header === undefined) return false;
  return header.split(",").some(candidate => candidate.trim() === etag);
}

/**
 * Hostnames a browser reaches a local daemon by. A DNS-rebinding page resolves its own name to
 * 127.0.0.1, so the socket cannot tell it apart; only the `Host` header (the name the browser
 * typed) can. The port is deliberately not part of this: behind a container port mapping or a
 * reverse proxy the page is addressed to a port the daemon never bound.
 */
export const LOOPBACK_HOSTNAMES: ReadonlySet<string> = new Set(["127.0.0.1", "localhost", "[::1]"]);

/** Hostnames besides loopback that a deployment answers to; empty unless `--public-host` names some. */
export type PublicHosts = ReadonlySet<string>;

/** `Host` grammar: a bracketed IPv6 literal or a name, then an optional decimal port. `::1:4737` is malformed. */
const HOST_PATTERN = /^(\[[0-9a-f:.]+\]|[^\s:[\]/?#@]+)(?::(\d{1,5}))?$/iu;

/** Lower-cased hostname (IPv6 keeps its brackets) and port of a `Host`-style `name[:port]`; `undefined` when malformed. */
function parseHost(host: string): { name: string; port: string | undefined } | undefined {
  const match = HOST_PATTERN.exec(host.trim());
  if (match === null) return undefined;
  return { name: match[1]!.toLowerCase(), port: match[2] };
}

/** Whether a request addressed to `host` may reach the daemon at all. Missing or malformed is a no. */
export function allowedHost(host: string | undefined, publicHosts: PublicHosts): boolean {
  if (host === undefined) return false;
  const parsed = parseHost(host);
  return parsed !== undefined && (LOOPBACK_HOSTNAMES.has(parsed.name) || publicHosts.has(parsed.name));
}

/** Command-line `--public-host` values normalised the way `Host` is compared: lower-case, no port. */
export function publicHostSet(hosts: Iterable<string>): PublicHosts {
  const names = new Set<string>();
  for (const host of hosts) {
    const parsed = parseHost(host);
    if (parsed === undefined || parsed.port !== undefined) throw new Error(`Invalid public host: ${host} (a hostname without a port)`);
    names.add(parsed.name);
  }
  return names;
}

/**
 * 421 for every request whose `Host` is not one the daemon is known by, before any route runs
 * (RFC 9110 §15.5.20: the server is not able to produce a response for that authority). Mounted
 * first so the private bridges, the MCP endpoint, health, and the page are all behind it.
 */
export function hostAllowlist(publicHosts: PublicHosts): MiddlewareHandler {
  return async (context, next) => {
    if (!allowedHost(context.req.header("host"), publicHosts)) return context.json({ error: "host-not-allowed" }, 421);
    await next();
  };
}

const ACCESS_REQUIRED = "Every request to the Rerail daemon needs its access capability. "
  + "Run rerail manage to open the dashboard with it, or send the x-rerail-access header with the accessToken in daemon.json.";

/**
 * The page itself: its shell and the static files it is built from, which the npm package ships to anyone and hold
 * nothing of the person's. A browser loads them without the capability and then sends it on every request that reads
 * or changes anything. An allowlist, so a route added later is guarded unless it is one of these.
 */
const PUBLIC_PAGE_FILE = /^\/(?:index\.html)?$|^\/(?!api\/)[\w./-]*\.(?:js|mjs|css|svg|png|ico|woff2?|map|txt)$/u;

/** The most one-time codes kept at once; issuing past it forgets the oldest, whose link then fails. */
const MAX_DASHBOARD_CODES = 64;

/** What the exchange answers for a code it does not hold. */
const ACCESS_CODE_INVALID = "This dashboard link was used already or has expired. Run rerail manage for a new one.";

/**
 * The one-time codes a dashboard link carries in place of the capability. Each is exchanged at most once, within
 * `ttlMs` of its issue, and then forgotten: a link a browser's history, sync or an extension kept opens nothing later,
 * and a page sent to a link with a code the daemon never issued gets nothing to store. Codes are kept by their digest.
 *
 * A code is issued to `remember` the browser that exchanges it ({@link RememberedBrowsers}) only where no caller ever
 * sees it: the daemon hands its link to its own opener. A code a caller is given (`POST /access/code`, for a link a
 * command prints) connects a browser until the daemon stops, and registers no key: whoever holds the capability or
 * reads such a code could otherwise register a key of its own and keep access past every restart.
 */
export class DashboardAccessCodes {
  /** Each live code's digest, when it expires and whether it remembers its browser, oldest first. */
  readonly #codes = new Map<string, { expires: number; remember: boolean }>();
  readonly #ttlMs: number;
  readonly #now: () => number;

  constructor({ ttlMs = DASHBOARD_CODE_TTL_MS, now = Date.now }: { ttlMs?: number; now?: () => number } = {}) {
    this.#ttlMs = ttlMs;
    this.#now = now;
  }

  /** A fresh code, exchangeable once within the lifetime; `remember` only for a link no caller sees. */
  issue({ remember = false }: { remember?: boolean } = {}): string {
    this.#forgetExpired();
    const code = randomBytes(32).toString("base64url");
    this.#codes.set(codeDigest(code), { expires: this.#now() + this.#ttlMs, remember });
    if (this.#codes.size > MAX_DASHBOARD_CODES) this.#codes.delete(this.#codes.keys().next().value!);
    return code;
  }

  /**
   * `code`, when it is one this issued and has not expired or been redeemed: whether it remembers its browser.
   * Undefined otherwise. It is forgotten either way.
   */
  redeem(code: string | undefined): { readonly remember: boolean } | undefined {
    this.#forgetExpired();
    if (code === undefined || code === "") return undefined;
    const digest = codeDigest(code);
    const issued = this.#codes.get(digest);
    this.#codes.delete(digest);
    return issued === undefined ? undefined : { remember: issued.remember };
  }

  #forgetExpired(): void {
    const now = this.#now();
    for (const [digest, { expires }] of this.#codes) if (expires <= now) this.#codes.delete(digest);
  }
}

function codeDigest(code: string): string {
  return createHash("sha256").update(code).digest("hex");
}

/** How the access check reaches the browsers a loopback daemon remembers: the store, and the dashboard's own origin. */
export interface RememberedBrowserAccess {
  readonly browsers: RememberedBrowsers;
  origin(): string;
}

/**
 * The capability every request must carry as `x-rerail-access`, but the page's own files and the exchange of a
 * dashboard link's one-time code. `Host` and `Origin` say where a request claims to come from, which any client can
 * write, and on loopback another user of the machine or a sandboxed process allowed localhost reaches the socket too;
 * this says the caller was given the capability, which lives in the person's 0600 home. A header and not a cookie: a
 * cookie is sent to every server on the same host whatever its port, so another localhost server would receive it, and
 * a browser cannot send a custom header to another origin without a CORS preflight, which this daemon never answers,
 * so no other site can forge one either. The page keeps the capability in its origin's storage, from the exchange of
 * the code in the link that opened it (`POST` {@link DAEMON_ACCESS_EXCHANGE_PATH} with the code in
 * {@link DAEMON_ACCESS_CODE_HEADER}), which answers the capability once per code `codes` issued and 401 otherwise.
 *
 * Where `remembered` is given (a loopback daemon of a home), a page on the dashboard's own origin opened by a link the
 * daemon handed its own opener (a code issued to `remember`, never one a caller was given) also gives the public half
 * of its browser's key with the code, and the answer names the key (`browserKey`). After a restart, that page gets the
 * new capability from a challenge ({@link DAEMON_ACCESS_CHALLENGE_PATH}) its key signs
 * ({@link DAEMON_ACCESS_RESUME_PATH}), with no link ({@link RememberedBrowsers}). Both answer only a request whose
 * `Origin` is the dashboard's own; any other is refused (403). `Origin` keeps browsers on other sites out; a process
 * can write it, which is why only a code no process saw registers a key.
 */
export function accessCapability(token: string, codes: DashboardAccessCodes, remembered?: RememberedBrowserAccess): MiddlewareHandler {
  return async (context, next) => {
    if (context.req.method === "POST" && context.req.path === DAEMON_ACCESS_EXCHANGE_PATH) {
      context.header("cache-control", "no-store");
      const redeemed = codes.redeem(context.req.header(DAEMON_ACCESS_CODE_HEADER));
      if (redeemed === undefined) return context.json({ error: "access-code-invalid", message: ACCESS_CODE_INVALID }, 401);
      let browserKey: string | undefined;
      if (redeemed.remember && remembered !== undefined && context.req.header("origin") === remembered.origin()) {
        const body = await requestBody(context);
        browserKey = await remembered.browsers.remember(body?.publicKey, remembered.origin(), body?.replaces);
      }
      return context.json(browserKey === undefined ? { accessToken: token } : { accessToken: token, browserKey });
    }
    if (remembered !== undefined && context.req.method === "POST"
      && (context.req.path === DAEMON_ACCESS_CHALLENGE_PATH || context.req.path === DAEMON_ACCESS_RESUME_PATH)) {
      context.header("cache-control", "no-store");
      const origin = remembered.origin();
      if (context.req.header("origin") !== origin) return context.json({ error: "access-origin-forbidden" }, 403);
      if (context.req.path === DAEMON_ACCESS_CHALLENGE_PATH) return context.json({ challenge: remembered.browsers.challenge() });
      const refused = await remembered.browsers.resume(await requestBody(context), origin);
      if (refused !== undefined) return context.json({ error: refused, message: ACCESS_RESUME_REFUSED }, 401);
      return context.json({ accessToken: token });
    }
    const pageFile = (context.req.method === "GET" || context.req.method === "HEAD") && PUBLIC_PAGE_FILE.test(context.req.path);
    if (pageFile || sameSecret(context.req.header(DAEMON_ACCESS_HEADER), token)) {
      await next();
      // The address that opened the page may still carry a code: no request from it names that address.
      if (pageFile) context.header("referrer-policy", "no-referrer");
      return;
    }
    return context.json({ error: "access-required", message: ACCESS_REQUIRED }, 401);
  };
}

/** What a resume that was refused is told: the browser has to be connected again from a fresh link. */
const ACCESS_RESUME_REFUSED = "This browser is not one the Rerail daemon remembers. Run rerail manage to connect it.";

/** A request's JSON body as an object's fields, or undefined when it has none. */
async function requestBody(context: Context): Promise<Record<string, unknown> | undefined> {
  const body: unknown = await context.req.json().catch(() => undefined);
  return typeof body === "object" && body !== null ? body as Record<string, unknown> : undefined;
}

/**
 * 413 for a request whose body is longer than `maxBytes`, before any route reads it: a declared `Content-Length` is
 * refused unread, and a chunked body is counted as it arrives and refused once it passes the limit.
 */
export function requestBodyLimit(maxBytes: number): MiddlewareHandler {
  return bodyLimit({
    maxSize: maxBytes,
    onError: context => context.json({ error: "request-too-large", message: `The request body is larger than the ${maxBytes} bytes this route takes.` }, 413),
  });
}

/**
 * Whether a browser-reported `Origin` is a page this daemon serves: an allowlisted hostname on the
 * port the request was addressed to. The request's `Host` supplies the port rather than the
 * daemon's bound one, because behind a container port mapping or a reverse proxy both headers
 * come from the same browser and describe the same page. `Host` may omit a default port that
 * `URL` already strips from `origin.host`, so both sides are normalised the same way.
 */
function sameOrigin(origin: string, host: string | undefined, publicHosts: PublicHosts): boolean {
  if (host === undefined) return false;
  let parsed: URL;
  try {
    parsed = new URL(origin);
  } catch {
    return false;
  }
  if (parsed.protocol !== "http:" && parsed.protocol !== "https:") return false;
  const originName = parsed.hostname.toLowerCase();
  if (!LOOPBACK_HOSTNAMES.has(originName) && !publicHosts.has(originName)) return false;
  const requested = parseHost(host);
  if (requested === undefined) return false;
  const defaultPort = parsed.protocol === "http:" ? "80" : "443";
  return (parsed.port === "" ? defaultPort : parsed.port) === (requested.port ?? defaultPort);
}

/**
 * Mount every operation as an HTTP route and publish the OpenAPI document that
 * the generated web client is built from.
 */
export function createRerailApi(
  stores: RerailApiStores,
  operations: readonly Operation[],
  info: { version: string; publicHosts?: PublicHosts },
): OpenAPIHono {
  // `PRAGMA data_version` counts from zero on each new SQLite connection, so a catalog tag minted
  // before a restart could otherwise match one minted after.
  const instanceSalt = randomBytes(8).toString("hex");
  /** `RESULT_ETAG_OPERATIONS` results by operation and input, oldest first. */
  const remembered = new Map<string, RememberedResult>();
  const publicHosts = info.publicHosts ?? new Set<string>();
  const app = new OpenAPIHono({
    defaultHook: (result, context) =>
      result.success ? undefined : context.json({ error: "invalid-request" as const, issues: result.error.issues }, 400),
  });

  // Browsers always send Origin on a cross-origin write; Rerail's own processes send none at all.
  // A served page is same-origin with the API, so nothing else has a legitimate reason to write.
  app.use("/api/*", async (context, next) => {
    const origin = context.req.header("origin");
    if (context.req.method !== "GET" && origin !== undefined && !sameOrigin(origin, context.req.header("host"), publicHosts)) {
      return context.json({ error: "api-origin-forbidden" }, 403);
    }
    await next();
  });

  // The framework parses bodies with JSON.parse, which keeps the last of repeated keys; check the raw text first, for
  // every request with a body, whatever `Content-Type` it names: the framework reads `application/JSON` as JSON too.
  // A body that is not JSON passes, and the route's own parse refuses it.
  app.use("/api/*", async (context, next) => {
    if (context.req.method !== "GET" && context.req.method !== "HEAD") {
      const duplicate = duplicateJsonKeyError(await context.req.text(), "request body");
      if (duplicate !== undefined) return context.json({ error: "duplicate-key", message: duplicate }, 400);
    }
    await next();
  });

  mountChangeStream(app, stores, instanceSalt);

  for (const operation of operations) {
    const route = createRoute({
      operationId: operation.id,
      method: operation.method.toLowerCase() as Lowercase<Operation["method"]>,
      path: operation.path,
      summary: operation.summary,
      request: {
        ...(operation.params === undefined ? {} : { params: operation.params }),
        ...(operation.query === undefined ? {} : { query: operation.query }),
        ...(operation.body === undefined
          ? {}
          : { body: { required: true, content: { "application/json": { schema: operation.body } } } }),
      },
      responses: {
        200: jsonContent(operation.output, "Success"),
        ...(ETAG_OPERATIONS.has(operation.id)
          ? { 304: { description: "Unchanged since the tag in If-None-Match; the response has no body." } }
          : {}),
        400: jsonContent(z.union([invalidRequestSchema, errorSchema]), "Invalid request"),
        403: jsonContent(errorSchema, "Not permitted, e.g. a coding agent changing a set-up repository's rules"),
        404: jsonContent(errorSchema, "Not found"),
        409: jsonContent(errorSchema, "Conflict"),
        503: jsonContent(errorSchema, "A dependency the operation needs, such as the native kernel, is unavailable; "
          + "or not-on-disk: the write was made but could not be confirmed on the disk; "
          + "or database-busy: another process held the database's write lock for 5 s, and the write was not made"),
      },
    });
    app.openapi(route, async (context: Context) => {
      const validated = context.req as unknown as { valid(target: "param" | "query" | "json"): Record<string, unknown> | undefined };
      const input = { ...validated.valid("param"), ...validated.valid("query"), ...validated.valid("json") };
      const conditional = (etag: string): Response | undefined => {
        context.header("etag", etag);
        return matchesEtag(context.req.header("if-none-match"), etag) ? context.body(null, 304) : undefined;
      };
      try {
        if (DATABASE_ETAG_OPERATIONS.has(operation.id)) {
          // `dataVersion()` is a `PRAGMA data_version` read plus a local write counter, so it
          // catches commits from other processes as well as this daemon's own, at constant cost. A read for one
          // checkout or one repository also depends on the rules its main checkouts hold (`.rerail/rules`), which the
          // digest reads after recording them.
          const checkout = typeof input.checkout === "string" ? checkoutAt(stores, input.checkout, false).checkout : undefined;
          const repositoryKey = checkout === undefined && typeof input.repository === "string" ? repositoryKeyOf(stores, input.repository) : undefined;
          // `.rerail` rules Rerail turned off for their budget (decision 0796) are kept apart from the database.
          // The repository view also reads, for a rule turned off, each checkout that turned it off as it holds it now.
          const stopped = repositoryKey === undefined ? "" : stoppedCheckoutsDigest(stores, repositoryKey);
          const digest = `${checkoutRuleCatalog(stores, checkout, repositoryKey).digest}:${budgetStopsVersion()}:${stopped}`;
          const unchanged = conditional(entityTag(operation.id, instanceSalt, normalizedInput(input), stores.dataVersion(), digest));
          if (unchanged !== undefined) return unchanged;
        }
        if (RESULT_ETAG_OPERATIONS.has(operation.id)) {
          const key = `${operation.id}\u0000${normalizedInput(input)}`;
          // The history a result reads, and the rule catalog (`rules_activity` lists the installed packs' and
          // repository's `.rerail/rules` rules), so a pack or `.rerail/rules` edit shows without waiting for a session
          // write. Read the scoped catalog before `historyVersion()` so any rule recording it performs is reflected in
          // the cached version key.
          let catalogDigest = stores.ruleCatalog().digest;
          if (operation.id === "rules_activity") {
            const repositoryKey = typeof input.repository === "string" ? repositoryKeyOf(stores, input.repository) : undefined;
            let checkout;
            if (typeof input.checkout === "string") {
              try {
                const found = checkoutAt(stores, input.checkout, false).checkout;
                if (repositoryKey === undefined || found.repositoryKey === repositoryKey) checkout = found;
              } catch {
                checkout = undefined;
              }
            }
            catalogDigest = checkoutRuleCatalog(stores, checkout, repositoryKey).digest;
          }
          const history = stores.historyVersion();
          const version = history === undefined ? undefined : `${history}\u0000${catalogDigest}`;
          const known = remembered.get(key);
          if (known !== undefined && known.version === version) {
            return conditional(known.etag) ?? context.json(known.result, 200);
          }
          const result = await invokeOperation(operation, stores, input, { kind: "person" });
          const etag = entityTag(operation.id, JSON.stringify(result) ?? "");
          remembered.delete(key);
          if (version !== undefined) remembered.set(key, { version, etag, result });
          if (remembered.size > REMEMBERED_RESULTS) remembered.delete(remembered.keys().next().value!);
          return conditional(etag) ?? context.json(result, 200);
        }
        // `/api` callers are people (the dashboard, the CLI); coding agents come through `/mcp`.
        const result = await invokeOperation(operation, stores, input, { kind: "person" });
        return context.json(result, 200);
      } catch (error) {
        if (error instanceof ApiError) return context.json({ error: error.code, message: error.message }, error.status as 400);
        throw error;
      }
    });
  }

  app.doc31("/openapi.json", {
    openapi: "3.1.0",
    info: { title: "Rerail", version: info.version, description: "Rules, sessions, events, and work links for one project database." },
  });
  return app;
}
