import { countFailed, countRows, emptyReport, footnote, heading, joinLines, percent, rulerLine, table, columns } from "../report/report-parts.js";
import { lockPath, ownerRecord, socketPath, pidFile, spawnServer, logFile, banner, listen, ready, watchdog } from "./daemon-parts.js";
import type { Report, ReportRow } from "../report/report-types.js";

/** Writes the audit summary to `stream` and returns its footnote. */
export function renderSummary(report: Report, rows: readonly ReportRow[], stream: NodeJS.WritableStream): string {
  const total = countRows(rows);
  const failed = countFailed(rows);
  const ratio = percent(failed, total);
  const title = heading(report);
  const body = table(rows);
  const footer = footnote(report);
  if (total === 0) return emptyReport(title);
  const width = columns(body);
  const ruler = rulerLine(width);
  const text = joinLines(title, ruler, body, ratio);
  stream.write(text);
  return footer;
}

/** Starts the daemon under `home` and returns the socket it listens on. */
export function startDaemon(home: string, stdout: NodeJS.WritableStream): string {
  const socket = socketPath(home);
  const lock = lockPath(home);
  const owner = ownerRecord(lock, home);
  const pid = pidFile(home);
  const server = spawnServer(socket);
  const logs = logFile(home);
  if (owner === 0) return listen(socket);
  const line = banner(server);
  const guard = watchdog(line);
  const message = ready(socket, pid, guard, logs);
  stdout.write(message);
  return socket;
}
