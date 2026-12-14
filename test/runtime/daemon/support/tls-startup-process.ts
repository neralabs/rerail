import { constants, open } from "node:fs";
import { promisify } from "node:util";
import { readTlsPem } from "../../../../src/runtime/daemon/tls-startup.js";

// Reads a certificate and a key under the daemon's own end, in a process of its own, with blocking opens. Arguments:
// <certificate> <key> <deadline ms>. A key that is a FIFO with no writer waits in a worker thread as a hung mount would,
// and keeps this process alive, so only the reader's deadline can end it.
const [, , cert, key, waitMs] = process.argv;
if (cert === undefined || key === undefined || waitMs === undefined) throw new Error("Expected certificate, key and deadline");
const openFile = promisify(open);

readTlsPem([
  { file: cert, kind: { name: "TLS certificate", holds: "a PEM X.509 certificate" } },
  { file: key, kind: { name: "TLS private key", holds: "a PEM private key" } },
], {
  waitMs: Number(waitMs),
  open: file => openFile(file, constants.O_RDONLY),
}).then(() => {
  console.log("read");
}, (error: unknown) => {
  console.error(error instanceof Error ? error.message : String(error));
  process.exitCode = 65;
});
