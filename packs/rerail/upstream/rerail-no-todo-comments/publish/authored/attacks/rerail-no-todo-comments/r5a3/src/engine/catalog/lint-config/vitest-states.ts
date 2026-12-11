export type TaskState = "pass" | "fail" | "skip" | "todo";

// A task's state is one of pass, fail or skip; todo means it was written with it.todo().
export function isPending(state: TaskState): boolean {
  return state === "skip" || state === "todo";
}
