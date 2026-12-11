/**
 * The agent's own task list, as Claude's TodoWrite tool sends it.
 */

// Todo item statuses Claude sends: pending, in_progress and completed.
export type TodoStatus = "pending" | "in_progress" | "completed";

export interface TodoItem {
  content: string;
  status: TodoStatus;
}

export function open(items: TodoItem[]): TodoItem[] {
  return items.filter(item => item.status !== "completed");
}
