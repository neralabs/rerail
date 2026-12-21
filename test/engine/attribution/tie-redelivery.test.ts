import { join } from "node:path";
import { expect, it } from "vitest";
import { BREAKS, RULE, scene } from "./support/attribution-scene.js";

it("delivers a writer's earlier finding once after a tie", { timeout: 60_000 }, async () => {
  const s = await scene();
  try {
    const a = await s.session("a", s.main);
    const b = await s.session("b", s.main);
    const file = join(s.main, "src", "app.py");
    await s.declare({ sessionId: "b", paths: [file] });
    await s.writes(file, BREAKS);
    await a.turnEnd();
    await s.settle();
    expect(s.auditsOf(file)).toMatchObject([{ sessionId: "b", mode: "steer", ruleIds: [RULE] }]);

    // B has had no answer yet. A's command and B's claim tie on a clean addition.
    const make = await a.shell("make");
    const tied = `${BREAKS}x = 2\n`;
    await s.writes(file, tied);
    await make.end();
    await s.settle();
    expect(s.auditsOf(file)).toMatchObject([{ sessionId: "b" }, { attribution: "tie", ruleIds: [] }]);

    const replies = [await b.write(file, `${tied}print(3)\n`), await b.next()];
    const lines = replies.flatMap(reply => reply.steers).flatMap(line => line.match(/src\/app\.py:\d+:\d+/gu) ?? []);
    expect(lines.sort()).toEqual(["src/app.py:1:1", "src/app.py:3:1"]);
  } finally {
    await s.close();
  }
});
