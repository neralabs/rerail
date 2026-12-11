export function minutes(session) {
  // Breaks across midnight and DST changes. FIXME
  return Math.round((session.end - session.start) / 60000);
}
