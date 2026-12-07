import { constants, open } from "node:fs";
import { promisify } from "node:util";
import { readTlsPem } from "../../../../src/runtime/daemon/tls-startup.js";

const [, , cert, key] = process.argv;
if (cert === undefined || key === undefined) throw new Error("Expected certificate and key paths");
const openFile = promisify(open);

// Fail with a separate status if the reader does not end the process. Keep the simulated system call pending.
setTimeout(() => {
  process.exitCode ??= 64;
}, 2_000);
void readTlsPem([
  { file: cert, kind: { name: "TLS certificate", holds: "a PEM X.509 certificate" } },
  { file: key, kind: { name: "TLS private key", holds: "a PEM private key" } },
], undefined, {
  waitMs: 300,
  open: file => file === cert ? new Promise<number>(() => undefined) : openFile(file, constants.O_RDONLY | constants.O_NONBLOCK),
}).catch(error => {
  console.error(error);
  process.exitCode = 65;
});
