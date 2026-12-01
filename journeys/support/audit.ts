import type { DaemonClient } from "./daemon-client.js";

/**
 * Waits for the session's audit of its last edit to finish. A hook returns after a short wait whether or not the audit
 * is done (a Python rule set takes a second or more), and the violations an audit finds are written when it ends.
 */
export async function auditSettled(api: DaemonClient, sessionId: string): Promise<void> {
  const deadline = Date.now() + 60_000;
  while (Date.now() < deadline) {
    const { audit } = await api.get<{ audit: { status: string } | null }>(`/api/sessions/${sessionId}`);
    if (audit === null || audit.status !== "running") return;
    await new Promise((resolve) => setTimeout(resolve, 100));
  }
  throw new Error(`the audit of session ${sessionId} was still running after 60 s`);
}
