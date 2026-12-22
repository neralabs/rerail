import { vi } from "vitest";
import type { DaemonFetch } from "../../../src/runtime/daemon-control.js";
import * as http from "../../../src/runtime/daemon/http.js";

/** Tests with a real daemon alongside a simulated one forward only the real daemon's calls. */
export const sendDaemonRequest = http.requestDaemon;

/** Supply the HTTP request for clients that discover their daemon internally. Leave global fetch alone. */
export function stubDaemonRequest(request: DaemonFetch = sendDaemonRequest) {
  return vi.spyOn(http, "requestDaemon").mockImplementation(request);
}
