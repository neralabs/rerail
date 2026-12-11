interface Session { id: string; startedAt: number }

export function newest(sessions: Session[]): Session | undefined {
  // @ts-expect-error TODO: toSorted needs lib es2023, bump the tsconfig target
  const sorted: Session[] = sessions.toSorted((a, b) => b.startedAt - a.startedAt);
  return sorted[0];
}
