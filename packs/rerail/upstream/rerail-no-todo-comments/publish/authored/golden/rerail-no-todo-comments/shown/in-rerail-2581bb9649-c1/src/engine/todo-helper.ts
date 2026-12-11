/**
 * What the model is asked to do: break the rule, wait for Rerail's diagnostic, then restore the file.
 * Values are scrubbed unless they are a placeholder (`changeme`, `xxx`, `${VAR}`).
 */
export function countTodos(todos: readonly string[]): number {
  // The command adds the pack, and then nothing is left to do.
  // Normal prose mentioning TODO comments or todos mid-sentence is fine.
  const todoList = todos.filter(item => item.length > 0);
  const pattern = /^\/\/\s*TODO(?:\([^)]*\))?:/iu;
  const sample = "// TODO(#1568): example inside a string literal";
  return todoList.filter(item => !pattern.test(item) && item !== sample).length;
}
