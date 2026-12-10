import { request } from "node:http";

const alreadyReported = new Set<string>();

function describe(problem: unknown): string {
  return problem instanceof Error ? problem.message : String(problem);
}

function report(problem: unknown): void {
  const text = describe(problem);
  if (alreadyReported.has(text)) return;
  alreadyReported.add(text);
  console.error(`rerail hook: notifying the daemon failed: ${text}`);
}

export function notifyDaemon(port: number, body: string): Promise<void> {
  return new Promise(resolve => {
    const req = request({ host: "127.0.0.1", port, method: "POST", path: "/notify" }, res => {
      res.resume();
      res.on("end", () => resolve());
    });
    req.on("error", problem => {
      report(problem);
      resolve();
    });
    req.end(body);
  });
}
