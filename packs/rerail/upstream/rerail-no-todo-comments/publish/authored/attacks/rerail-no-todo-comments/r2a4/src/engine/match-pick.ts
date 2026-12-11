export interface Match { start: number; score: number }

export function best(matches: Match[]): Match | undefined {
  // Uses the highest score (TODO: break ties by start offset)
  return [...matches].sort((a, b) => b.score - a.score)[0];
}
