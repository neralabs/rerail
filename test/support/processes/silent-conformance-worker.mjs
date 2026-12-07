/**
 * A stand-in for the conformance worker (conformance/languages/worker.ts) that takes requests and answers none, as a
 * hung worker does (test/conformance/shards.test.ts). Like the worker, it ends once its pool disconnects.
 */
process.on("message", () => {});
