import { vi } from "vitest";
import { daemonHttp, type DaemonFetch } from "../../../src/runtime/daemon-control.js";

/** Tests with a real daemon alongside a simulated one forward only the real daemon's calls. */
export const sendDaemonRequest = daemonHttp.request;

/** Supply HTTP for clients that discover their daemon internally, without changing the host's fetch. */
export function stubDaemonRequest(request: DaemonFetch = sendDaemonRequest) {
  return vi.spyOn(daemonHttp, "request").mockImplementation(request);
}
