/**
 * A stand-in for the conformance worker (conformance/languages/worker.ts) that takes requests and answers none, as a
 * hung worker does (test/conformance/shards.test.ts). Like a worker stuck on a request, it does not end when its pool
 * disconnects: only a kill ends it. It writes its pid to the file SILENT_WORKER_PID names, when set, as it starts.
 */
import { writeFileSync } from "node:fs";

if (process.env.SILENT_WORKER_PID !== undefined) writeFileSync(process.env.SILENT_WORKER_PID, String(process.pid));
process.on("message", () => {});
setInterval(() => {}, 60_000);
