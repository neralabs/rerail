export interface TodoItem {
  id: number;
  text: string;
}

const TODO_MARKER = /\bTODO\b/i;

export class TodoStore {
  private todos: TodoItem[] = [];

  add(text: string): TodoItem {
    const todo = { id: this.todos.length + 1, text };
    this.todos.push(todo);
    return todo;
  }

  // Returns items whose text looks like a deferred-work note.
  flagged(): TodoItem[] {
    return this.todos.filter((todo) => TODO_MARKER.test(todo.text));
  }

  describe(): string {
    return "TODO: " + this.todos.length + " items";
  }
}
