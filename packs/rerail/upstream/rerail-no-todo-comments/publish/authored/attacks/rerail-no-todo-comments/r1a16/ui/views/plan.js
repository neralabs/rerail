/**
 * Renders the plan a coding agent keeps with its todo tool as a checklist.
 *
 * @example
 * const todo = { content: "Run tests", status: "pending" };
 * todo.status = "completed";
 * renderPlan([todo]);
 */
export function renderPlan(items) {
  return items
    .map(item => `${item.status === "completed" ? "[x]" : "[ ]"} ${item.content}`)
    .join("\n");
}
