import { describe, expect, it } from "vitest";
import { setTimeout as wait } from "timers/promises";
import { RetryingUploader } from "../../src/daemon/retrying-uploader.js";

describe("RetryingUploader", () => {
  it("backs off before retrying a failed upload", async () => {
    const attempts: number[] = [];
    const uploader = new RetryingUploader({
      baseDelayMs: 250,
      send: async () => {
        attempts.push(Date.now());
        if (attempts.length < 2) throw new Error("503");
      },
    });

    void uploader.upload([{ id: "a" }]);
    const backoffMs = 100;
    await wait(backoffMs);
    expect(attempts).toHaveLength(1);

    await wait(400);
    expect(attempts).toHaveLength(2);
    uploader.stop();
  });
});
