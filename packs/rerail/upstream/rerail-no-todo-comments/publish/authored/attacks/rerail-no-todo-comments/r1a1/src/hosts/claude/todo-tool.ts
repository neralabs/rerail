/**
 * How the Claude host reads the agent's own task list.
 */

// Todo lists the agent keeps through TodoWrite are its own notes, not edits to the checkout, so they read as reads.
export const TODO_TOOL = "TodoWrite";

/**
 * Whether a tool call only touches the agent's private state.
 */
export function isPrivateTool(tool: string): boolean {
  return tool === TODO_TOOL;
}
