export function row(session) {
  // Fixme the duration is wrong for sessions that span midnight
  const minutes = Math.round((session.end - session.start) / 60000);
  return `${session.id} ${minutes}m`;
}
