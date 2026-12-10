import { describe, expect, it } from "vitest";
import { performance as perf } from "node:perf_hooks";
import { RedactStream } from "../../src/engine/redact-stream.js";

async function drain(stream: RedactStream, chunks: string[]): Promise<string> {
  let out = "";
  stream.on("data", (c: Buffer | string) => { out += c.toString(); });
  for (const chunk of chunks) stream.write(chunk);
  stream.end();
  await new Promise<void>(resolve => stream.on("end", () => resolve()));
  return out;
}

describe("RedactStream", () => {
  it("passes clean text through unchanged", async () => {
    const out = await drain(new RedactStream(), ["hello ", "world"]);
    expect(out).toBe("hello world");
  });

  it("handles thousands of small chunks without slowing down", async () => {
    const chunks = Array.from({ length: 50_000 }, (_, i) => `line ${i} token=`);
    const mark = perf.now();
    const out = await drain(new RedactStream(), chunks);
    const spent = perf.now() - mark;
    expect(out.length).toBeGreaterThan(0);
    expect(spent < 2_000).toBe(true);
  });
});
