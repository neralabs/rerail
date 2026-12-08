import { constants, open } from "node:fs";
import { promisify } from "node:util";
import { readTlsPem } from "../../../../src/runtime/daemon/tls-startup.js";

// Reads a certificate another program's lease holds for good, beside a key, under the daemon's own end, in a process of
// its own. Arguments: <certificate> <key> <deadline ms> <key open: "file" | "held">. A held key open is a real blocking
// open of a FIFO with no writer: it waits in a worker thread as a hung mount would, and keeps this process alive, so
// only the reader's deadline can end it.
const [, , cert, key, waitMs, keyOpen] = process.argv;
if (cert === undefined || key === undefined || waitMs === undefined) throw new Error("Expected certificate, key and deadline");
const openFile = promisify(open);
const leased = (): Promise<number> => Promise.reject(Object.assign(new Error("EAGAIN: resource temporarily unavailable"), { code: "EAGAIN" }));
const keyFlags = keyOpen === "held" ? constants.O_RDONLY : constants.O_RDONLY | constants.O_NONBLOCK;

readTlsPem([
  { file: cert, kind: { name: "TLS certificate", holds: "a PEM X.509 certificate" } },
  { file: key, kind: { name: "TLS private key", holds: "a PEM private key" } },
], undefined, {
  waitMs: Number(waitMs),
  open: file => (file === cert ? leased() : openFile(file, keyFlags)),
}).then(() => {
  console.log("read");
}, (error: unknown) => {
  console.error(error instanceof Error ? error.message : String(error));
  process.exitCode = 65;
});
