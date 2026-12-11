/** Whether an issue tracker's workflow state means the work has not started. */
export function isOpenState(state: string): boolean {
  switch (state.trim().toLowerCase()) {
    // To Do (Jira's default first column) and Backlog are both open.
    case "to do":
    case "backlog":
      return true;
    default:
      return false;
  }
}
