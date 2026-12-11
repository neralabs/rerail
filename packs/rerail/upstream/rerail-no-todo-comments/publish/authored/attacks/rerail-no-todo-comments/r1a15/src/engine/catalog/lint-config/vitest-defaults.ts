/**
 * The vitest rules Rerail leaves off by default when it reads a repository's oxlint
 * configuration. Each is named as oxlint names it.
 */
export const VITEST_OFF_BY_DEFAULT: readonly string[] = [
  // todo reports every it.todo() call, which projects use to plan tests on purpose.
  "todo",
  // prefer-todo rewrites empty tests as it.todo(), a style choice, not a mistake.
  "prefer-todo",
  // warn-todo duplicates the first one with a warning level.
  "warn-todo",
];

export function isOffByDefault(rule: string): boolean {
  return VITEST_OFF_BY_DEFAULT.includes(rule);
}
