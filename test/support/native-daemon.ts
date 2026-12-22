import { subscribe, unsubscribe } from "node:diagnostics_channel";
import { mkdir } from "node:fs/promises";
import { IncomingMessage, ServerResponse } from "node:http";
import { join } from "node:path";
import { RerailDaemon } from "../../src/daemon/index.js";
import { defaultRerailDatabasePath, defaultRerailHome } from "../../src/engine/index.js";
import { holdHomeAsDaemon } from "./processes/home-lock.js";

function httpExchange(message: unknown) {
  if (typeof message !== "object" || message === null || !("request" in message) || !("response" in message)) return;
  return { request: message.request, response: message.response };
}

/** Stands in a list of a daemon's answers for one whose connection closed before Node had handed all of it over. */
export const UNFINISHED = "closed unfinished";

/** The status of `response` once Node has handed all of it to the connection, or {@link UNFINISHED} when it closed first. */
function finishedAnswer(response: ServerResponse): Promise<number | typeof UNFINISHED> {
  // Node emits "close" after "finish" for an answer it finished, so the first of the two decides.
  return new Promise(resolve => {
    response.once("finish", () => resolve(response.statusCode));
    response.once("close", () => resolve(UNFINISHED));
  });
}

/**
 * Count both listeners in this process: events on the engine socket and reads on the dashboard port. Each event's
 * answer is read once its response finishes or closes: over a Windows pipe a hook can have its whole reply before
 * the daemon's write of it completes.
 */
export async function daemonRequests<T>(run: () => Promise<T>, onEvent?: (incoming: IncomingMessage) => void) {
  const requests: string[] = [];
  const answers: Array<Promise<number | typeof UNFINISHED>> = [];
  const count = (message: unknown): void => {
    const { request, response } = httpExchange(message) ?? {};
    if (!(request instanceof IncomingMessage) || !(response instanceof ServerResponse)) return;
    requests.push(`${request.method} ${request.url?.split("?")[0]}`);
    if (request.url === "/events") {
      answers.push(finishedAnswer(response));
      onEvent?.(request);
    }
  };
  subscribe("http.server.request.start", count);
  let result: T;
  try {
    result = await run();
  } finally {
    unsubscribe("http.server.request.start", count);
  }
  return { result, requests, eventAnswers: await Promise.all(answers) };
}

export const eventRequests = process.platform === "win32" ? ["POST /proof", "POST /events"] : ["POST /events"];

const daemons: RerailDaemon[] = [];
const homeReleases: Array<() => void> = [];

/**
 * Exercise the real HTTP/native boundary while retaining deterministic failure injection in Node. A restart passes the port the daemon it replaces held.
 * The daemon holds its home as one started through its entry does ({@link holdHomeAsDaemon}).
 */
export async function startNativeTestDaemon(cwd: string, port = 0): Promise<RerailDaemon> {
  const home = defaultRerailHome();
  await mkdir(home, { recursive: true });
  homeReleases.push(holdHomeAsDaemon(home));
  const daemon = await RerailDaemon.start({
    version: "test",
    workspaceRoot: cwd,
    databasePath: defaultRerailDatabasePath(),
    stateFile: join(home, "daemon.json"),
    port,
  });
  daemons.push(daemon);
  return daemon;
}

export async function closeNativeTestDaemons(): Promise<void> {
  await Promise.all(daemons.splice(0).map(daemon => daemon.close()));
  for (const release of homeReleases.splice(0)) release();
}
