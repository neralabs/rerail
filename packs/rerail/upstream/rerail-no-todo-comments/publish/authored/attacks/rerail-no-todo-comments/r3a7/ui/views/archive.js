export function visible(sessions) {
  // TODO list the archived sessions too, behind a toggle
  return sessions.filter(s => !s.archived);
}
