import { createWriteStream, type WriteStream } from "node:fs";

let logStreamFailureReported = false;

function reportLogStreamFailure(streamError: Error): void {
  if (logStreamFailureReported) return;
  logStreamFailureReported = true;
  process.stderr.write(`rerail: the daemon log stopped, so later lines go nowhere: ${streamError.message}\n`);
}

export function openDaemonLog(path: string): WriteStream {
  const stream = createWriteStream(path, { flags: "a" });
  stream.on("error", reportLogStreamFailure);
  return stream;
}
