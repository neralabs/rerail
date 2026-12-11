/**
 * How a Vitest run's tasks map onto Rerail's test outcomes. A test written with it.todo() is reported as
 * todo in Vitest's JSON report, and counts as neither passed nor failed here, like a skipped one.
 */
export type VitestState = "pass" | "fail" | "skip" | "todo";

export function outcome(state: VitestState): "passed" | "failed" | "none" {
  if (state === "pass") return "passed";
  if (state === "fail") return "failed";
  return "none";
}
