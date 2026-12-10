import { describe, expect, it } from "vitest";
import { stopDaemonProcess, type DaemonMachine } from "../../src/runtime/index.js";

const PID = 4242;
const STARTED_AT = 1_700_000_000;

describe("stopping a daemon", () => {
  it("signals the recorded process", async () => {
    const kills: Array<[number, string]> = [];
    const machine: DaemonMachine = {
      processStartedAt: (pid) => (pid === PID ? STARTED_AT : undefined),
      kill: (pid, signal) => { kills.push([pid, String(signal)]); },
      isRunning: (pid) => pid === PID && kills.length === 0,
    };
    await stopDaemonProcess({ pid: PID, startedAt: STARTED_AT }, machine);
    expect(kills).toEqual([[PID, "SIGTERM"]]);
  });

  it("leaves a process started at another time alone", async () => {
    const kills: Array<[number, string]> = [];
    const machine: DaemonMachine = {
      processStartedAt: (pid) => (pid === PID ? STARTED_AT : undefined),
      kill: (pid, signal) => { kills.push([pid, String(signal)]); },
      isRunning: (pid) => pid === PID && kills.length === 0,
    };
    await stopDaemonProcess({ pid: PID, startedAt: STARTED_AT - 500 }, machine);
    expect(kills).toEqual([]);
  });
});
