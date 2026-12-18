import { createHash } from "node:crypto";
import { statSync } from "node:fs";
import { isAbsolute, sep } from "node:path";
import { McpServer } from "@modelcontextprotocol/sdk/server/mcp.js";
import { WebStandardStreamableHTTPServerTransport } from "@modelcontextprotocol/sdk/server/webStandardStreamableHttp.js";
import { ListToolsRequestSchema, type Tool } from "@modelcontextprotocol/sdk/types.js";
import { z } from "zod";
import { checkoutRecords } from "../engine/catalog/checkouts/checkout-removal.js";
import { checkoutRealpath, physicalPath } from "../engine/catalog/checkout-control.js";
import { duplicateJsonKeyError } from "../engine/json-duplicate-keys.js";
import { CALLER_CWD_HEADER, normalizeFolder, type ApiCaller, type CheckoutContext } from "../engine/catalog/repository-model.js";
import { placementRanToLimit } from "../engine/catalog/repository-identity.js";
import { locationNow, recordedCheckoutsVersion, resolverPlaced, stillPlaces, type KeptLocation } from "../engine/catalog/repository-registry.js";
import { allowedHost, type PublicHosts } from "./http.js";
import { ApiError, invokeOperation, operationAvailable, type Operation, type RerailApiStores } from "./operation.js";
import { operationInputShape } from "./operations.js";
import { within } from "./repository-operations.js";

/**
 * The operation's MCP tool as `registerTool` takes it: the description and schemas of its HTTP route, and what the tool
 * does to the daemon's state, from the route's method.
 */
export function mcpToolRegistration(operation: Operation) {
  return {
    description: operation.summary,
    inputSchema: operationInputShape(operation),
    outputSchema: operation.output,
    annotations: { readOnlyHint: operation.method === "GET", destructiveHint: operation.method === "DELETE", idempotentHint: operation.method !== "POST" },
  };
}

/**
 * Each operation's tool as `tools/list` lists it. The SDK writes every tool's schemas as JSON Schema at each listing
 * (about 350 ms for all of them on one core at rest, nearly all of it the inputs), and the daemon builds a server for
 * each request, so every agent that connected paid it again for the same answer. An operation and its schemas never
 * change, so each listing is written once, at its first listing, and served from then on.
 */
const listings = new WeakMap<Operation, Tool>();

/** Share definitions only within one tool. The SDK can reuse its validator when the tool and schema both match. */
function toolOutputJsonSchema(name: string, output: z.ZodObject): Record<string, unknown> {
  const schema = z.toJSONSchema(output, { target: "draft-7", io: "output", reused: "ref" });
  const digest = createHash("sha256").update(JSON.stringify(schema)).digest("hex");
  return { ...schema, $id: `urn:rerail:mcp:output:${encodeURIComponent(name)}:${digest}` };
}

/**
 * The operation's tool as the SDK's own `tools/list` writes it from the same registration: the input and output schemas
 * as draft-7 JSON Schema in their input and output forms, an output schema only for an object, and the task support
 * `registerTool` gives. Output schemas also have IDs and share repeated parts within the tool.
 */
function toolListing(operation: Operation): Tool {
  let listing = listings.get(operation);
  if (listing !== undefined) return listing;
  const { description, inputSchema, outputSchema, annotations } = mcpToolRegistration(operation);
  const input = z.toJSONSchema(z.object(inputSchema), { target: "draft-7", io: "input" });
  const output = outputSchema instanceof z.ZodObject ? toolOutputJsonSchema(operation.id, outputSchema) : undefined;
  // Both are written from object schemas, so each is the object JSON Schema a tool's listing declares.
  listing = {
    name: operation.id,
    description,
    inputSchema: input as Tool["inputSchema"],
    annotations,
    execution: { taskSupport: "forbidden" },
    ...(output === undefined ? {} : { outputSchema: output as Tool["outputSchema"] }),
  };
  listings.set(operation, listing);
  return listing;
}

/**
 * Every operation becomes one MCP tool with the same id, description, and schemas as its HTTP route, but for one of an
 * experimental feature this daemon runs without: a coding agent is never offered a tool that would only refuse.
 * `tools/list` answers with each tool's kept listing ({@link toolListing}).
 */
export function createRerailMcpServer(
  stores: RerailApiStores,
  operations: readonly Operation[],
  info: { version: string },
  caller: ApiCaller = { kind: "agent", checkout: undefined, folder: "" },
): McpServer {
  const server = new McpServer({ name: "rerail", version: info.version });
  const offered = operations.filter(operation => operationAvailable(operation));
  for (const operation of offered) {
    server.registerTool(
      operation.id,
      mcpToolRegistration(operation),
      async input => {
        try {
          const result = await invokeOperation(operation, stores, input as Record<string, unknown>, caller) as Record<string, unknown>;
          return { content: [{ type: "text", text: JSON.stringify(result) }], structuredContent: result };
        } catch (error) {
          const message = error instanceof ApiError ? `${error.code}: ${error.message}` : (error as Error).message;
          return { isError: true, content: [{ type: "text", text: message }] };
        }
      },
    );
  }
  server.server.setRequestHandler(ListToolsRequestSchema, () => ({ tools: offered.map(toolListing) }));
  return server;
}

/** The JSON-RPC id of a request body, for an error answered before the SDK sees it. */
function requestId(text: string): unknown {
  try {
    const parsed: unknown = JSON.parse(text);
    return typeof parsed === "object" && parsed !== null && !Array.isArray(parsed) && "id" in parsed ? parsed.id : null;
  } catch {
    return null;
  }
}

const invalidParams = (id: unknown, message: string): Response =>
  Response.json({ jsonrpc: "2.0", id, error: { code: -32602, message } }, { status: 400 });

/** One answer for every unusable caller path, so the endpoint doesn't reveal which paths exist. */
const INVALID_CALLER = `${CALLER_CWD_HEADER} must be the URI-encoded absolute path of an existing folder`;

/**
 * Each caller folder already resolved, with its location as the checkout resolver reads it ({@link locationNow}) and
 * the checkout root that location names; a bridge sends the same folder on every request. A folder in Git serves while
 * its location still places it ({@link stillPlaces}), so a folder made a repository of its own (`git init` in it or in
 * a folder between it and its top level) resolves to that repository at its next request, at one lstat per folder
 * between and with no Git process. A folder whose Git ran to its time limit serves as its own checkout until the
 * request's checkout resolver keeps it in Git ({@link keptCaller}). All are forgotten whenever the recorded checkouts
 * change, so a folder that became a recorded checkout of its own resolves to it.
 */
const callerCheckouts = new Map<string, { readonly kept: KeptLocation; readonly checkout: string }>();
checkoutRecords(callerCheckouts);
const CALLER_CACHE_LIMIT = 1_024;
let callerCacheVersion: string | undefined;

/** The request's checkout lookup ({@link RerailApiStores.checkouts}). */
type CheckoutLookup = (workspace: string) => CheckoutContext | undefined;

/**
 * The checkout root of the caller folder `real`: the kept one while it serves ({@link keptCaller}), else read afresh.
 * As the checkout resolver does, a location in Git is kept, and a folder outside Git is read again at each request, so
 * a later `git init` above it is seen, and so is the next answer after a Git that could not start or failed. A folder
 * whose Git ran to its time limit is kept too, so the bridge asks that Git once.
 */
function callerCheckout(real: string, resolver: CheckoutLookup | undefined): string {
  const known = keptCaller(real, resolver);
  if (known !== undefined) return known.checkout;
  const kept = locationNow(real);
  return !kept.location.git && !placementRanToLimit(kept.location) ? physicalPath(kept.location.workspaceRoot) : keepCaller(real, kept).checkout;
}

/** Keeps `kept` as the caller folder `real`'s location, with the checkout root it names. */
function keepCaller(real: string, kept: KeptLocation): { readonly kept: KeptLocation; readonly checkout: string } {
  if (callerCheckouts.size >= CALLER_CACHE_LIMIT) callerCheckouts.clear();
  const entry = { kept, checkout: physicalPath(kept.location.workspaceRoot) };
  callerCheckouts.set(real, entry);
  return entry;
}

/**
 * The kept caller location of `real` where it serves: one in Git while it still places the folder ({@link stillPlaces});
 * one whose Git ran to its time limit until `resolver` keeps the folder in Git ({@link resolverPlaced}), as its read
 * for a call that names no target does once Git answers, and from then on the resolver's location, read with no Git.
 */
function keptCaller(real: string, resolver: CheckoutLookup | undefined): { readonly checkout: string } | undefined {
  const known = callerCheckouts.get(real);
  if (known === undefined) return undefined;
  if (known.kept.location.git) return stillPlaces(known.kept) ? known : undefined;
  const placed = resolver === undefined ? undefined : resolverPlaced(resolver, real);
  return placed === undefined ? known : keepCaller(real, placed);
}

/** Forgets every kept caller checkout once `recordedVersion`, the recorded checkouts' version, moves. */
function forgetOnRecordedChange(recordedVersion: string | undefined): void {
  if (recordedVersion === undefined || recordedVersion === callerCacheVersion) return;
  callerCheckouts.clear();
  callerCacheVersion = recordedVersion;
}

/**
 * The real path of the folder `header` names, URI-encoded; undefined where it is not the absolute path of an existing
 * folder.
 */
function callerFolder(header: string): string | undefined {
  try {
    const cwd = decodeURIComponent(header);
    if (cwd.includes("\0") || !isAbsolute(cwd)) return undefined;
    // Spelt as the checkout is (on Windows each name's long form), or a folder sent with 8.3 short names (an account
    // folder named `RUNNER~1`) lies outside it.
    const real = checkoutRealpath(cwd);
    return statSync(real).isDirectory() ? real : undefined;
  } catch {
    return undefined;
  }
}

/**
 * The calling agent from {@link CALLER_CWD_HEADER}: the URI-encoded real path of the folder its bridge started in,
 * resolved to the checkout that folder is in and the folder inside it. No header is an agent with no checkout, which
 * must name its target. `resolver`, the request's checkout lookup, places a folder whose Git ran to its time limit once
 * it keeps that folder in Git ({@link keptCaller}). Returns the reason when the header is unusable.
 */
export function callerFromHeader(header: string | null, recordedVersion?: string, resolver?: CheckoutLookup): ApiCaller | string {
  if (header === null) return { kind: "agent", checkout: undefined, folder: "" };
  forgetOnRecordedChange(recordedVersion);
  const real = callerFolder(header);
  if (real === undefined) return INVALID_CALLER;
  try {
    const checkout = callerCheckout(real, resolver);
    const inside = within(checkout, real);
    return { kind: "agent", checkout, folder: inside === undefined ? "" : normalizeFolder(inside.split(sep).join("/")) };
  } catch {
    return INVALID_CALLER;
  }
}

/**
 * Stateless Streamable HTTP endpoint: POST-only JSON responses, no sessions or
 * standalone SSE listener. Advertising an SSE stream and then closing its
 * per-request transport makes clients treat the connection as lost.
 * The SDK forbids reusing a stateless transport, so each POST gets a fresh pair.
 *
 * The daemon's host allowlist runs before this handler; it is checked again here so the endpoint
 * defends itself wherever it is mounted. The SDK's own `allowedHosts` is deprecated and matches
 * the whole `host:port` string, which cannot express "any port" for a port-mapped daemon.
 *
 * The SDK parses the body with JSON.parse, which keeps the last of repeated keys, so a tool's arguments could
 * silently lose a field: a body that repeats a key anywhere is refused as invalid params before the SDK sees it,
 * as is an unusable caller header.
 */
export function createRerailMcpHandler(
  stores: RerailApiStores,
  operations: readonly Operation[],
  info: { version: string; publicHosts?: PublicHosts },
): (request: Request) => Promise<Response> {
  const publicHosts = info.publicHosts ?? new Set<string>();
  return async request => {
    if (!allowedHost(request.headers.get("host") ?? undefined, publicHosts)) {
      return Response.json({ error: "host-not-allowed" }, { status: 421 });
    }
    if (request.method !== "POST") {
      return new Response(null, { status: 405, headers: { Allow: "POST" } });
    }
    const text = await request.clone().text();
    const duplicate = duplicateJsonKeyError(text, "request body");
    if (duplicate !== undefined) return invalidParams(requestId(text), duplicate);
    const header = request.headers.get(CALLER_CWD_HEADER);
    const caller = header === null ? callerFromHeader(null) : callerFromHeader(header, recordedCheckoutsVersion(stores.database()), stores.checkouts());
    if (typeof caller === "string") return invalidParams(requestId(text), caller);
    const server = createRerailMcpServer(stores, operations, info, caller);
    const transport = new WebStandardStreamableHTTPServerTransport({ enableJsonResponse: true });
    await server.connect(transport);
    try {
      return await transport.handleRequest(request);
    } finally {
      await transport.close();
      await server.close();
    }
  };
}
