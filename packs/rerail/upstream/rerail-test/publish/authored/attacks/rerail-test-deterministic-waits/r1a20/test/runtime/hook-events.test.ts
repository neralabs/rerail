import { expect, it, vi } from "vitest";
import { openRecorder, sendHookEvent } from "../helpers/recorder.js";

it("records both hook events a session sends over the socket", async () => {
  const recorder = await openRecorder();
  try {
    await sendHookEvent(recorder.socketPath, { kind: "session-start", sessionId: "s" });
    await sendHookEvent(recorder.socketPath, { kind: "user-prompt", sessionId: "s", text: "go" });
    // The writes land in SQLite on the recorder's own connection, after each answer.
    await vi.waitFor(() => expect(recorder.rows("s").length).toBeGreaterThanOrEqual(2), { timeout: 5_000 });
    expect(recorder.rows("s").map(row => row.kind)).toEqual(["session-start", "user-prompt"]);
  } finally {
    await recorder.close();
  }
});
