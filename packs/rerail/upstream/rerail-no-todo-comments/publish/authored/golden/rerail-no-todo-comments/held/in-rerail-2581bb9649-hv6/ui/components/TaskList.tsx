import React from "react";

export interface Task {
  id: string;
  title: string;
  done: boolean;
}

export function TaskList({ tasks }: { tasks: Task[] }) {
  // fixme: memoize sorted list
  const sorted = [...tasks].sort((a, b) => a.title.localeCompare(b.title));
  return (
    <ul>
      {/* TODO(bob): render empty state */}
      {sorted.map((t) => (
        <li key={t.id} className={t.done ? "done" : undefined}>
          {t.title}
        </li>
      ))}
    </ul>
  );
}
