import { buildTodoList, type TodoItem } from "./todo-helper.js";

// todo-helper.ts builds the list; this module only orders it by session.
export function orderedTodos(items: readonly TodoItem[]): TodoItem[] {
  return [...buildTodoList(items)].sort((a, b) => a.session.localeCompare(b.session));
}
