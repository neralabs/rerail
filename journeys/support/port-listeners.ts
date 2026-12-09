/**
 * Which ports of a sandbox's block something listens on, and which process: a sandbox checks its block is free before
 * it gives it back, so a daemon left running cannot hold a port a later sandbox is given.
 */
import { spawnSync } from "node:child_process";
import { connect } from "node:net";

/**
 * Whether something accepts connections on `port` of a loopback address, IPv4's or IPv6's: a sandbox's daemon listens on
 * one of them, and a process left holding the port may listen on either.
 */
export async function listensOn(port: number): Promise<boolean> {
  const answers = await Promise.all(["127.0.0.1", "::1"].map((host) => acceptsOn(host, port)));
  return answers.some(Boolean);
}

/** Whether something accepts a connection on `host`:`port`; an address the machine lacks (no IPv6) accepts none. */
function acceptsOn(host: string, port: number): Promise<boolean> {
  return new Promise((resolve) => {
    const socket = connect({ host, port });
    socket.setTimeout(2_000);
    socket.once("connect", () => {
      socket.destroy();
      resolve(true);
    });
    socket.once("timeout", () => {
      socket.destroy();
      resolve(false);
    });
    socket.once("error", () => resolve(false));
  });
}

/** The ports from `first`, `count` of them, that something listens on. */
export async function listeningPorts(first: number, count: number): Promise<number[]> {
  const ports = Array.from({ length: count }, (_, index) => first + index);
  const listening = await Promise.all(ports.map(listensOn));
  return ports.filter((_, index) => listening[index]);
}

/**
 * The ids of the processes listening on TCP `port`, as the system lists them: `lsof` off Windows, `netstat -ano` on
 * Windows. None when the tool is missing or lists none.
 */
export function listenerPids(port: number, platform: NodeJS.Platform = process.platform): number[] {
  if (platform === "win32") {
    const listed = spawnSync("netstat", ["-ano", "-p", "TCP"], { encoding: "utf8" });
    return parseNetstatListeners(listed.stdout ?? "", port);
  }
  const listed = spawnSync("lsof", ["-nP", "-t", `-iTCP:${port}`, "-sTCP:LISTEN"], { encoding: "utf8" });
  return [...new Set((listed.stdout ?? "").split(/\s+/u).filter((word) => /^\d+$/u.test(word)).map(Number))];
}

/** The pids `netstat -ano` lists as LISTENING on `port`, on any local address. */
export function parseNetstatListeners(output: string, port: number): number[] {
  const pids = output.split(/\r?\n/u).flatMap((line) => {
    const columns = line.trim().split(/\s+/u);
    if (columns.length < 5 || columns[3] !== "LISTENING" || !columns[1]!.endsWith(`:${port}`)) return [];
    return /^\d+$/u.test(columns[4]!) ? [Number(columns[4])] : [];
  });
  return [...new Set(pids)];
}
